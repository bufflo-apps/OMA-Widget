//! Pure logic for OMA-Widget: calendar grid, percentages, clamps, formatting.
//! No I/O, no indexing — the widget stays light.

pub const THEMES: [&str; 10] = [
    "black",
    "dark-green",
    "navy",
    "dark-gray",
    "cafe-caramel",
    "light-gray",
    "slate-blue",
    "beige-pink",
    "lavender",
    "clean-white",
];

pub fn valid_theme(name: &str) -> bool {
    THEMES.contains(&name)
}

pub fn clamp_opacity(v: f64) -> f64 {
    if v.is_nan() {
        0.92
    } else {
        v.clamp(0.25, 1.0)
    }
}

pub fn clamp_scale(v: f64) -> f64 {
    if v.is_nan() {
        1.0
    } else {
        v.clamp(0.75, 1.5)
    }
}

/// CPU busy percentage between two /proc/stat samples (total, idle).
pub fn cpu_percent(prev_total: u64, prev_idle: u64, total: u64, idle: u64) -> f64 {
    let dt = total.saturating_sub(prev_total);
    if dt == 0 {
        return 0.0;
    }
    let di = idle.saturating_sub(prev_idle);
    ((dt.saturating_sub(di)) as f64 / dt as f64 * 100.0).clamp(0.0, 100.0)
}

pub fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64 * 100.0).clamp(0.0, 100.0)
    }
}

/// Human network speed, e.g. "1.2 MB/s".
pub fn format_rate(bytes_per_sec: f64) -> String {
    let v = if bytes_per_sec.is_nan() || bytes_per_sec < 0.0 {
        0.0
    } else {
        bytes_per_sec
    };
    if v < 1024.0 {
        format!("{:.0} B/s", v)
    } else if v < 1024.0 * 1024.0 {
        format!("{:.1} KB/s", v / 1024.0)
    } else if v < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB/s", v / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB/s", v / (1024.0 * 1024.0 * 1024.0))
    }
}

pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Weekday of a date, 0 = Sunday. Sakamoto's algorithm.
pub fn weekday(year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = year;
    if month < 3 {
        y -= 1;
    }
    let m = month.clamp(1, 12) as usize;
    ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + day as i32) % 7) as u32
}

/// Calendar grid for one month: rows of 7 cells, 0 = blank.
pub fn calendar_grid(year: i32, month: u32) -> Vec<[u32; 7]> {
    let first = weekday(year, month, 1) as usize;
    let days = days_in_month(year, month);
    let mut cells: Vec<u32> = vec![0; first];
    cells.extend(1..=days);
    while cells.len() % 7 != 0 {
        cells.push(0);
    }
    cells
        .chunks(7)
        .map(|c| {
            let mut row = [0u32; 7];
            row.copy_from_slice(c);
            row
        })
        .collect()
}

// ---------- v3: widget order, disk, battery, weather, cache ----------

/// All widget ids, in default order.
pub const WIDGETS: [&str; 7] = [
    "clock", "weather", "system", "battery", "calendar", "todo", "memo",
];

/// Clean a saved widget order: drop unknown/duplicate ids, append any
/// missing widget at the end (so a settings file from an older version
/// gains new widgets instead of losing them).
pub fn normalize_order(saved: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in saved {
        if WIDGETS.contains(&id.as_str()) && !out.contains(id) {
            out.push(id.clone());
        }
    }
    for id in WIDGETS {
        if !out.iter().any(|x| x == id) {
            out.push(id.to_string());
        }
    }
    out
}

/// Move one widget one step up (-1) or down (+1). Returns the new order;
/// moving past either end is a no-op.
pub fn move_widget(order: &[String], id: &str, dir: i32) -> Vec<String> {
    let mut out = normalize_order(order);
    if let Some(pos) = out.iter().position(|x| x == id) {
        let next = pos as i32 + dir.signum();
        if next >= 0 && (next as usize) < out.len() {
            out.swap(pos, next as usize);
        }
    }
    out
}

/// Disk usage percent from statvfs block counts, df-style:
/// used = blocks - bfree, denominator = used + bavail (reserved blocks
/// are not counted as free for the user).
pub fn disk_percent(blocks: u64, bfree: u64, bavail: u64) -> f64 {
    let used = blocks.saturating_sub(bfree);
    percent(used, used.saturating_add(bavail))
}

/// Battery percent from /sys/class/power_supply/BAT*/capacity text.
pub fn battery_percent(capacity_text: &str) -> Option<f64> {
    capacity_text
        .trim()
        .parse::<f64>()
        .ok()
        .map(|v| v.clamp(0.0, 100.0))
}

/// True when a cached value is still fresh. `at_ms`/`now_ms` are epoch
/// milliseconds; a timestamp in the future counts as stale (clock change).
pub fn cache_fresh(at_ms: i64, now_ms: i64, ttl_ms: i64) -> bool {
    at_ms > 0 && now_ms >= at_ms && now_ms - at_ms < ttl_ms
}

/// WMO weather code (Open-Meteo) to short text, English or Korean.
pub fn weather_text(code: i64, korean: bool) -> &'static str {
    match (code, korean) {
        (0, false) => "Clear",
        (0, true) => "맑음",
        (1..=2, false) => "Mostly clear",
        (1..=2, true) => "대체로 맑음",
        (3, false) => "Overcast",
        (3, true) => "흐림",
        (45 | 48, false) => "Fog",
        (45 | 48, true) => "안개",
        (51..=57, false) => "Drizzle",
        (51..=57, true) => "이슬비",
        (61..=67, false) => "Rain",
        (61..=67, true) => "비",
        (71..=77, false) => "Snow",
        (71..=77, true) => "눈",
        (80..=82, false) => "Showers",
        (80..=82, true) => "소나기",
        (85..=86, false) => "Snow showers",
        (85..=86, true) => "눈 소나기",
        (95..=99, false) => "Thunderstorm",
        (95..=99, true) => "천둥번개",
        (_, false) => "Unknown",
        (_, true) => "알 수 없음",
    }
}
