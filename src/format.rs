/// Formatea bytes a una unidad legible (KiB, MiB, GiB, …).
pub fn bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;

    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

/// Barra de progreso ASCII simple, rellena según porcentaje 0–100.
pub fn bar(percent: f32, width: usize) -> String {
    let clamped = percent.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f32).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    format!(
        "[{}{}] {:>5.1}%",
        "█".repeat(filled),
        "░".repeat(empty),
        clamped
    )
}

/// Formatea uptime en segundos a `Xd Yh Zm` / `Yh Zm` / `Zm`.
pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_formats_units() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1024), "1.00 KiB");
        assert_eq!(bytes(1024 * 1024), "1.00 MiB");
        assert_eq!(bytes(1024 * 1024 * 1024), "1.00 GiB");
    }

    #[test]
    fn bar_full_and_empty() {
        let empty = bar(0.0, 10);
        assert!(empty.contains("0.0%"));
        assert!(empty.contains('░'));

        let full = bar(100.0, 10);
        assert!(full.contains("100.0%"));
        assert!(full.contains('█'));
        assert!(!full.contains('░'));
    }

    #[test]
    fn bar_clamps_out_of_range() {
        assert!(bar(-10.0, 5).contains("0.0%"));
        assert!(bar(150.0, 5).contains("100.0%"));
    }

    #[test]
    fn uptime_formats() {
        assert_eq!(format_uptime(45), "0m");
        assert_eq!(format_uptime(90), "1m");
        assert_eq!(format_uptime(3_600 + 120), "1h 2m");
        assert_eq!(format_uptime(86_400 + 3_600 + 60), "1d 1h 1m");
    }
}
