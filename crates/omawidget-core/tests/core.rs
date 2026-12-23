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
