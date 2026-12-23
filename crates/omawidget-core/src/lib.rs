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
