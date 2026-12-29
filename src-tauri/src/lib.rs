use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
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
    show_weather: bool,
    show_battery: bool,
    show_todo: bool,
    /// Widget display order (ids); normalized on load/save.
    order: Vec<String>,
    /// Legacy single memo (v2). Migrated into `memos` on load; kept in
    /// the file so downgrading does not lose the first memo.
    memo: String,
    memos: Vec<Memo>,
    todos: Vec<Todo>,
    weather_city: String,
    /// Cached weather JSON (frontend-owned shape) + fetch time, so the
    /// widget shows instantly and only refetches after 30 minutes.
    weather_cache: String,
    weather_cache_at: i64,
    x: Option<i32>,
    y: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Memo {
    title: String,
    text: String,
}

impl Default for Memo {
    fn default() -> Self {
        Self {
            title: String::new(),
            text: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Todo {
    text: String,
    done: bool,
}

impl Default for Todo {
    fn default() -> Self {
        Self {
            text: String::new(),
            done: false,
        }
    }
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
            show_weather: true,
            show_battery: true,
            show_todo: true,
            order: omawidget_core::normalize_order(&[]),
            memo: String::new(),
            memos: Vec::new(),
            todos: Vec::new(),
            weather_city: "Seoul".into(),
            weather_cache: String::new(),
            weather_cache_at: 0,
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

/// In-memory settings cache: position saves, memo/todo auto-saves and the
/// tray read this instead of re-reading and re-parsing the file each time.
/// The file is read once at startup; every write updates the cache.
static SETTINGS_CACHE: Mutex<Option<Settings>> = Mutex::new(None);

fn normalize_settings(mut s: Settings) -> Settings {
    s.order = omawidget_core::normalize_order(&s.order);
    // migrate the v2 single memo into the memo list (once)
    if s.memos.is_empty() && !s.memo.is_empty() {
        s.memos.push(Memo {
            title: String::new(),
            text: s.memo.clone(),
        });
    }
    if s.memos.is_empty() {
        s.memos.push(Memo::default());
    }
    // keep legacy field in sync with the first memo for downgrade safety
    s.memo = s.memos.first().map(|m| m.text.clone()).unwrap_or_default();
    s
}

fn read_settings() -> Settings {
    if let Ok(cache) = SETTINGS_CACHE.lock() {
        if let Some(s) = cache.as_ref() {
            return s.clone();
        }
    }
    let s = normalize_settings(
        fs::read_to_string(settings_path())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default(),
    );
    if let Ok(mut cache) = SETTINGS_CACHE.lock() {
        *cache = Some(s.clone());
    }
    s
}

fn write_settings(s: &Settings) -> Result<(), String> {
    let s = normalize_settings(s.clone());
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
    // write to a temp file then rename, so a crash mid-write cannot
    // truncate the only copy of memos/todos
    let tmp = dir.join("settings.json.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, settings_path()).map_err(|e| e.to_string())?;
    if let Ok(mut cache) = SETTINGS_CACHE.lock() {
        *cache = Some(s);
    }
    Ok(())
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
    // bounded lists: the widget stays light no matter what the file holds
    settings.memos.truncate(50);
    settings.todos.truncate(500);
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
    // disk (statvfs) and battery change slowly: cached, refreshed at
    // most every 30s instead of on every 1s tick
    disk: f64,
    disk_at: Option<Instant>,
    battery: Option<f64>,
    battery_status: String,
    battery_at: Option<Instant>,
}

const SLOW_CACHE: Duration = Duration::from_secs(30);

struct StatsState(Mutex<Prev>);

#[derive(Serialize)]
struct Stats {
    cpu: f64,
    mem: f64,
    disk: f64,
    down_bps: f64,
    up_bps: f64,
    /// None when the machine has no battery (desktop).
    battery: Option<f64>,
    battery_status: String,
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
            total = v
                .split_whitespace()
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("MemAvailable:") {
            avail = v
                .split_whitespace()
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
        }
    }
    omawidget_core::percent(total.saturating_sub(avail), total)
}

fn read_net() -> (u64, u64) {
    let text = fs::read_to_string("/proc/net/dev").unwrap_or_default();
    let (mut rx, mut tx) = (0u64, 0u64);
    for line in text.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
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

/// Disk usage of "/" via the statvfs(2) syscall directly — no `df`
/// subprocess spawned every second (that was the v2 way).
#[repr(C)]
struct Statvfs {
    f_bsize: u64,
    f_frsize: u64,
    f_blocks: u64,
    f_bfree: u64,
    f_bavail: u64,
    f_files: u64,
    f_ffree: u64,
    f_favail: u64,
    f_fsid: u64,
    f_flag: u64,
    f_namemax: u64,
    f_spare: [i32; 6],
}

extern "C" {
    fn statvfs(path: *const std::os::raw::c_char, buf: *mut Statvfs) -> i32;
}

fn read_disk() -> f64 {
    let path = std::ffi::CString::new("/").unwrap();
    let mut buf = Statvfs {
        f_bsize: 0,
        f_frsize: 0,
        f_blocks: 0,
        f_bfree: 0,
        f_bavail: 0,
        f_files: 0,
        f_ffree: 0,
        f_favail: 0,
        f_fsid: 0,
        f_flag: 0,
        f_namemax: 0,
        f_spare: [0; 6],
    };
    let rc = unsafe { statvfs(path.as_ptr(), &mut buf) };
    if rc != 0 {
        return 0.0;
    }
    omawidget_core::disk_percent(buf.f_blocks, buf.f_bfree, buf.f_bavail)
}

/// First battery under /sys/class/power_supply (BAT0, BAT1, ...).
/// Returns (percent, status); percent is None on desktops with no battery.
fn read_battery() -> (Option<f64>, String) {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return (None, String::new());
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let kind = fs::read_to_string(dir.join("type")).unwrap_or_default();
        if kind.trim() != "Battery" {
            continue;
        }
        let cap = fs::read_to_string(dir.join("capacity")).unwrap_or_default();
        let status = fs::read_to_string(dir.join("status"))
            .unwrap_or_default()
            .trim()
            .to_string();
        return (omawidget_core::battery_percent(&cap), status);
    }
    (None, String::new())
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
    // slow values from cache (30s), fast values every tick
    if prev
        .disk_at
        .map_or(true, |at| now.duration_since(at) >= SLOW_CACHE)
    {
        prev.disk = read_disk();
        prev.disk_at = Some(now);
    }
    if prev
        .battery_at
        .map_or(true, |at| now.duration_since(at) >= SLOW_CACHE)
    {
        let (pct, status) = read_battery();
        prev.battery = pct;
        prev.battery_status = status;
        prev.battery_at = Some(now);
    }
    let (disk, battery, battery_status) = (prev.disk, prev.battery, prev.battery_status.clone());
    prev.cpu_total = total;
    prev.cpu_idle = idle;
    prev.rx = rx;
    prev.tx = tx;
    prev.at = Some(now);
    Stats {
        cpu,
        mem: read_mem(),
        disk,
        down_bps,
        up_bps,
        battery,
        battery_status,
    }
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
    let toggle = MenuItem::with_id(
        app,
        "click-through",
        "Toggle click-through",
        true,
        None::<&str>,
    )?;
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
