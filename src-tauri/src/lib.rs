use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::time::Instant;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition,
};

// ---------- settings ----------

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Settings {
    theme: String,
    language: String,
    opacity: f64,
    scale: f64,
    always_on_top: bool,
    click_through: bool,
    locked: bool,
    autostart: bool,
    show_clock: bool,
    show_system: bool,
    show_calendar: bool,
    show_memo: bool,
    memo: String,
    x: Option<i32>,
    y: Option<i32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "cafe-caramel".into(),
            language: "en".into(),
            opacity: 0.92,
            scale: 1.0,
            always_on_top: false,
            click_through: false,
            locked: false,
            autostart: false, // never auto-registered; only when user turns it on
            show_clock: true,
            show_system: true,
            show_calendar: true,
            show_memo: true,
            memo: String::new(),
            x: None,
            y: None,
        }
    }
}

fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("omawidget");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/omawidget")
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

fn read_settings() -> Settings {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn write_settings(s: &Settings) -> Result<(), String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(settings_path(), text).map_err(|e| e.to_string())
}

fn autostart_path() -> PathBuf {
    let cfg = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|x| !x.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
            PathBuf::from(home).join(".config")
        });
    cfg.join("autostart/omawidget.desktop")
}

/// Register/remove start-on-login. Only called from save_settings,
/// i.e. only after the user flips the toggle and presses Save.
fn sync_autostart(enabled: bool) -> Result<(), String> {
    let path = autostart_path();
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let body = format!(
            "[Desktop Entry]\nType=Application\nName=OMA-Widget\nExec={}\nX-GNOME-Autostart-enabled=true\n",
            exe.display()
        );
        fs::write(&path, body).map_err(|e| e.to_string())
    } else if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

#[tauri::command]
fn load_settings() -> Settings {
    read_settings()
}

#[tauri::command]
fn save_settings(mut settings: Settings) -> Result<String, String> {
    // keep saved position (frontend does not own it)
    let old = read_settings();
    settings.x = old.x;
    settings.y = old.y;
    settings.opacity = omawidget_core::clamp_opacity(settings.opacity);
    settings.scale = omawidget_core::clamp_scale(settings.scale);
    if !omawidget_core::valid_theme(&settings.theme) {
        settings.theme = "cafe-caramel".into();
    }
    write_settings(&settings)?;
    sync_autostart(settings.autostart)?;
    Ok("saved".into())
}

#[tauri::command]
fn save_position(x: i32, y: i32) -> Result<(), String> {
    let mut s = read_settings();
    s.x = Some(x);
    s.y = Some(y);
    write_settings(&s)
}

/// Apply window-level options. Click-through is applied separately by the
/// frontend only when the settings panel is closed, so the user can never
/// lock themselves out of the panel they are looking at.
#[tauri::command]
fn apply_window(
    window: tauri::WebviewWindow,
    always_on_top: bool,
    click_through: bool,
    scale: f64,
) -> Result<(), String> {
    let scale = omawidget_core::clamp_scale(scale);
    window
        .set_always_on_top(always_on_top)
        .map_err(|e| e.to_string())?;
    window
        .set_ignore_cursor_events(click_through)
        .map_err(|e| e.to_string())?;
    window
        .set_size(LogicalSize::new(360.0 * scale, 640.0 * scale))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn reset_position(window: tauri::WebviewWindow) -> Result<(), String> {
    window
        .set_position(LogicalPosition::new(40.0, 40.0))
        .map_err(|e| e.to_string())?;
    save_position(40, 40)
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

// ---------- system stats (1s tick, /proc only, no indexing) ----------

#[derive(Default)]
struct Prev {
    cpu_total: u64,
    cpu_idle: u64,
    rx: u64,
    tx: u64,
    at: Option<Instant>,
}

struct StatsState(Mutex<Prev>);

#[derive(Serialize)]
struct Stats {
    cpu: f64,
    mem: f64,
    disk: f64,
    down_bps: f64,
    up_bps: f64,
}

fn read_cpu() -> (u64, u64) {
    let text = fs::read_to_string("/proc/stat").unwrap_or_default();
    if let Some(line) = text.lines().next() {
        let nums: Vec<u64> = line
            .split_whitespace()
            .skip(1)
            .filter_map(|n| n.parse().ok())
            .collect();
        if nums.len() >= 5 {
            let total: u64 = nums.iter().sum();
            let idle = nums[3] + nums[4]; // idle + iowait
            return (total, idle);
        }
    }
    (0, 0)
}

fn read_mem() -> f64 {
    let text = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total = 0u64;
    let mut avail = 0u64;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("MemTotal:") {
            total = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("MemAvailable:") {
            avail = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0);
        }
    }
    omawidget_core::percent(total.saturating_sub(avail), total)
}

fn read_net() -> (u64, u64) {
    let text = fs::read_to_string("/proc/net/dev").unwrap_or_default();
    let (mut rx, mut tx) = (0u64, 0u64);
    for line in text.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else { continue };
        if iface.trim() == "lo" {
            continue;
        }
        let nums: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|n| n.parse().ok())
            .collect();
        if nums.len() >= 9 {
            rx += nums[0];
            tx += nums[8];
        }
    }
    (rx, tx)
}

fn read_disk() -> f64 {
    let out = Command::new("df").args(["-kP", "/"]).output();
    if let Ok(out) = out {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = text.lines().nth(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 5 {
                if let Some(p) = cols[4].strip_suffix('%') {
                    if let Ok(v) = p.parse::<f64>() {
                        return v.clamp(0.0, 100.0);
                    }
                }
            }
        }
    }
    0.0
}

#[tauri::command]
fn get_stats(state: tauri::State<'_, StatsState>) -> Stats {
    let (total, idle) = read_cpu();
    let (rx, tx) = read_net();
    let now = Instant::now();
    let mut prev = state.0.lock().unwrap();
    let cpu = if prev.at.is_some() {
        omawidget_core::cpu_percent(prev.cpu_total, prev.cpu_idle, total, idle)
    } else {
        0.0
    };
    let (down_bps, up_bps) = match prev.at {
        Some(at) => {
            let secs = now.duration_since(at).as_secs_f64().max(0.001);
            (
                rx.saturating_sub(prev.rx) as f64 / secs,
                tx.saturating_sub(prev.tx) as f64 / secs,
            )
        }
        None => (0.0, 0.0),
    };
    *prev = Prev { cpu_total: total, cpu_idle: idle, rx, tx, at: Some(now) };
    Stats { cpu, mem: read_mem(), disk: read_disk(), down_bps, up_bps }
}

// ---------- tray (click-through escape hatch) ----------

fn open_settings(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_ignore_cursor_events(false); // always escape click-through
        let _ = w.show();
        let _ = w.set_focus();
    }
    let _ = app.emit("open-settings", ());
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "click-through", "Toggle click-through", true, None::<&str>)?;
    let reset = MenuItem::with_id(app, "reset", "Reset position", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &toggle, &reset, &quit])?;

    let mut builder = TrayIconBuilder::new()
        .tooltip("OMA-Widget")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "settings" => open_settings(app),
            "click-through" => {
                let mut s = read_settings();
                s.click_through = !s.click_through;
                let _ = write_settings(&s);
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_ignore_cursor_events(s.click_through);
                }
                let _ = app.emit("settings-changed", ());
            }
            "reset" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_position(LogicalPosition::new(40.0, 40.0));
                }
                let _ = save_position(40, 40);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open_settings(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .manage(StatsState(Mutex::new(Prev::default())))
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            save_position,
            apply_window,
            reset_position,
            quit_app,
            get_stats
        ])
        .setup(|app| {
            build_tray(app)?;
            // restore saved position / always-on-top / size (click-through is
            // applied by the frontend after first paint, with a notice)
            let s = read_settings();
            if let Some(w) = app.get_webview_window("main") {
                if let (Some(x), Some(y)) = (s.x, s.y) {
                    let _ = w.set_position(PhysicalPosition::new(x, y));
                }
                let _ = w.set_always_on_top(s.always_on_top);
                let scale = omawidget_core::clamp_scale(s.scale);
                let _ = w.set_size(LogicalSize::new(360.0 * scale, 640.0 * scale));
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running OMA-Widget");
}
