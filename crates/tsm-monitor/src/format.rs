// SPDX-License-Identifier: GPL-3.0-or-later

pub fn pad_left(text: &str, width: usize) -> String {
    format!("{text:>width$}")
}

pub fn trunc_int(value: f64) -> i64 {
    if value.is_nan() { 0 } else { value as i64 }
}

pub fn format_fixed(value: f64, decimals: usize) -> String {
    if value.is_nan() {
        "nan".to_owned()
    } else if value.is_infinite() {
        if value > 0.0 { "inf".to_owned() } else { "-inf".to_owned() }
    } else {
        format!("{value:.decimals$}")
    }
}

pub fn python_float_string(value: f64) -> String {
    if value.is_nan() {
        "nan".to_owned()
    } else if value.is_infinite() {
        if value > 0.0 { "inf".to_owned() } else { "-inf".to_owned() }
    } else if value.fract() == 0.0 && value.abs() < 1e16 {
        format!("{value:.1}")
    } else {
        format!("{value}")
    }
}

const BYTE_SYMBOLS: [&str; 8] = ["K", "M", "G", "T", "P", "E", "Z", "Y"];

fn bytes_to_human_parts(bytes: u64) -> (f64, &'static str) {
    for (index, symbol) in BYTE_SYMBOLS.iter().enumerate().rev() {
        let divisor = 1u128 << ((index + 1) * 10);
        if u128::from(bytes) >= divisor {
            return (bytes as f64 / divisor as f64, symbol);
        }
    }
    (bytes as f64, "B")
}

pub fn bytes_to_human(bytes: u64) -> String {
    let (value, symbol) = bytes_to_human_parts(bytes);
    format!("{value:.1}{symbol}")
}

pub fn bytes_rate_to_human(bytes: u64) -> String {
    let (value, symbol) = bytes_to_human_parts(bytes);
    format!("{value:.1} {symbol}/s")
}

pub fn bytes_rate_in_unit(bytes: u64, unit: &str) -> Option<String> {
    let index = BYTE_SYMBOLS.iter().position(|symbol| symbol.eq_ignore_ascii_case(unit))?;
    let divisor = (1u128 << ((index + 1) * 10)) as f64;
    Some(format!("{:.1}", bytes as f64 / divisor))
}

pub fn timedelta_string(total_seconds: u64) -> String {
    let days = total_seconds / 86_400;
    let rest = total_seconds % 86_400;
    let clock = format!("{}:{:02}:{:02}", rest / 3600, rest % 3600 / 60, rest % 60);
    match days {
        0 => clock,
        1 => format!("1 day, {clock}"),
        _ => format!("{days} days, {clock}"),
    }
}

pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_like_python() {
        assert_eq!(pad_left("50", 3), " 50");
        assert_eq!(pad_left("2.40", 4), "2.40");
        assert_eq!(pad_left("12345", 3), "12345");
    }

    #[test]
    fn bytes_to_human_matches_psutil() {
        assert_eq!(bytes_to_human(0), "0.0B");
        assert_eq!(bytes_to_human(1023), "1023.0B");
        assert_eq!(bytes_to_human(1024), "1.0K");
        assert_eq!(bytes_to_human(1_061_000_000), "1011.8M");
        assert_eq!(bytes_to_human(5_368_709_120), "5.0G");
        assert_eq!(bytes_rate_to_human(1_061_000_000), "1011.8 M/s");
        assert_eq!(bytes_rate_to_human(12), "12.0 B/s");
    }

    #[test]
    fn rate_in_fixed_unit_has_no_suffix() {
        assert_eq!(bytes_rate_in_unit(83_886_080, "M").as_deref(), Some("80.0"));
        assert_eq!(bytes_rate_in_unit(512, "k").as_deref(), Some("0.5"));
        assert_eq!(bytes_rate_in_unit(1, "X"), None);
    }

    #[test]
    fn timedelta_matches_python() {
        assert_eq!(timedelta_string(4_294_036), "49 days, 16:47:16");
        assert_eq!(timedelta_string(3_661), "1:01:01");
        assert_eq!(timedelta_string(90_000), "1 day, 1:00:00");
    }

    #[test]
    fn fixed_and_capitalize() {
        assert_eq!(format_fixed(2.4, 2), "2.40");
        assert_eq!(format_fixed(f64::NAN, 2), "nan");
        assert_eq!(python_float_string(75.845), "75.845");
        assert_eq!(python_float_string(3.0), "3.0");
        assert_eq!(capitalize("broken CLOUDS"), "Broken clouds");
        assert_eq!(trunc_int(-2.7), -2);
        assert_eq!(trunc_int(f64::NAN), 0);
    }
}
