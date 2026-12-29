use omawidget_core::*;

#[test]
fn themes_ten_and_default_valid() {
    assert_eq!(THEMES.len(), 10);
    assert!(valid_theme("cafe-caramel"));
    assert!(!valid_theme("nope"));
}

#[test]
fn clamps() {
    assert_eq!(clamp_opacity(2.0), 1.0);
    assert_eq!(clamp_opacity(0.0), 0.25);
    assert_eq!(clamp_opacity(f64::NAN), 0.92);
    assert_eq!(clamp_scale(9.0), 1.5);
    assert_eq!(clamp_scale(0.1), 0.75);
}

#[test]
fn cpu_and_percent() {
    assert!((cpu_percent(100, 50, 200, 100) - 50.0).abs() < 0.001);
    assert_eq!(cpu_percent(100, 50, 100, 50), 0.0);
    assert_eq!(percent(1, 4), 25.0);
    assert_eq!(percent(1, 0), 0.0);
}

#[test]
fn rates() {
    assert_eq!(format_rate(512.0), "512 B/s");
    assert_eq!(format_rate(2048.0), "2.0 KB/s");
    assert_eq!(format_rate(3.0 * 1024.0 * 1024.0), "3.0 MB/s");
    assert_eq!(format_rate(-5.0), "0 B/s");
}

#[test]
fn calendar_dec_2026() {
    // 2026-12-01 is a Tuesday (2), 31 days.
    assert_eq!(weekday(2026, 12, 1), 2);
    assert_eq!(days_in_month(2026, 12), 31);
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    let grid = calendar_grid(2026, 12);
    assert_eq!(grid[0], [0, 0, 1, 2, 3, 4, 5]);
    let flat: Vec<u32> = grid.iter().flatten().copied().filter(|d| *d > 0).collect();
    assert_eq!(flat.len(), 31);
    assert_eq!(*flat.last().unwrap(), 31);
}

#[test]
fn widget_order_normalize_and_move() {
    // old v2 settings have no order at all
    assert_eq!(normalize_order(&[]).len(), 7);
    // unknown + duplicate dropped, missing appended
    let saved = vec![
        "memo".to_string(),
        "nope".to_string(),
        "memo".to_string(),
        "clock".to_string(),
    ];
    let out = normalize_order(&saved);
    assert_eq!(out[0], "memo");
    assert_eq!(out[1], "clock");
    assert_eq!(out.len(), 7);
    // move up/down, ends are no-ops
    let base = normalize_order(&[]);
    let moved = move_widget(&base, "weather", -1);
    assert_eq!(moved[0], "weather");
    assert_eq!(moved[1], "clock");
    assert_eq!(move_widget(&base, "clock", -1), base);
    assert_eq!(move_widget(&base, "memo", 1), base);
}

#[test]
fn disk_battery_cache_weather() {
    // 100 blocks, 40 free, 35 available to user -> used 60 / (60+35)
    assert!((disk_percent(100, 40, 35) - 63.157).abs() < 0.01);
    assert_eq!(disk_percent(0, 0, 0), 0.0);
    assert_eq!(battery_percent("87\n"), Some(87.0));
    assert_eq!(battery_percent("120"), Some(100.0));
    assert_eq!(battery_percent(""), None);
    assert!(cache_fresh(1_000, 1_500, 1_000));
    assert!(!cache_fresh(1_000, 2_000, 1_000));
    assert!(!cache_fresh(0, 500, 1_000));
    assert!(!cache_fresh(2_000, 1_000, 5_000));
    assert_eq!(weather_text(0, false), "Clear");
    assert_eq!(weather_text(61, true), "비");
    assert_eq!(weather_text(999, false), "Unknown");
}
