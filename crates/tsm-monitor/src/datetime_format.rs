// SPDX-License-Identifier: GPL-3.0-or-later

use chrono::{Datelike, Locale, NaiveDateTime, Timelike};

use crate::locale_patterns::{LOCALE_PATTERNS, LocalePatterns};

const DEFAULT_LOCALE: &str = "en_US";
const PRESETS: [&str; 4] = ["short", "medium", "long", "full"];

pub fn system_locale() -> String {
    normalize_locale(&sys_locale::get_locale().unwrap_or_default())
}

pub fn normalize_locale(raw: &str) -> String {
    let base = raw.split(['.', '@']).next().unwrap_or("").replace('-', "_");
    if base.is_empty() || base == "C" || base == "POSIX" {
        DEFAULT_LOCALE.to_owned()
    } else {
        base
    }
}

pub fn format_date(moment: &NaiveDateTime, format: &str, locale: &str) -> String {
    let patterns = patterns_for(locale);
    let pattern = expand_preset(format, &patterns.date);
    format_pattern(moment, pattern, locale)
}

pub fn format_time(moment: &NaiveDateTime, format: &str, locale: &str) -> String {
    let patterns = patterns_for(locale);
    let pattern = expand_preset(format, &patterns.time);
    format_pattern(moment, pattern, locale)
}

fn expand_preset<'a>(format: &'a str, presets: &[&'static str; 4]) -> &'a str {
    match PRESETS.iter().position(|preset| *preset == format) {
        Some(index) => presets[index],
        None => format,
    }
}

fn patterns_for(locale: &str) -> &'static LocalePatterns {
    let language = locale.split('_').next().unwrap_or("");
    LOCALE_PATTERNS
        .iter()
        .find(|entry| entry.tag.eq_ignore_ascii_case(locale))
        .or_else(|| {
            LOCALE_PATTERNS
                .iter()
                .find(|entry| entry.tag.split('_').next().is_some_and(|tag_language| tag_language == language))
        })
        .unwrap_or(&LOCALE_PATTERNS[0])
}

fn chrono_locale(locale: &str) -> Locale {
    if let Ok(found) = Locale::try_from(locale) {
        return found;
    }
    let language = locale.split('_').next().unwrap_or("");
    let region = match language {
        "en" => "US",
        "uk" => "UA",
        "ja" => "JP",
        "zh" => "CN",
        "ko" => "KR",
        "sv" => "SE",
        "da" => "DK",
        "cs" => "CZ",
        "el" => "GR",
        "he" => "IL",
        "nb" | "nn" => "NO",
        "ar" => "SA",
        "et" => "EE",
        "sl" => "SI",
        "vi" => "VN",
        "sr" => "RS",
        "hr" => "HR",
        other => return Locale::try_from(format!("{other}_{}", other.to_uppercase()).as_str()).unwrap_or(Locale::en_US),
    };
    Locale::try_from(format!("{language}_{region}").as_str()).unwrap_or(Locale::en_US)
}

fn localized(moment: &NaiveDateTime, specifier: &str, locale: Locale) -> String {
    moment.and_utc().format_localized(specifier, locale).to_string()
}

fn first_chars(text: &str, count: usize) -> String {
    text.chars().take(count).collect()
}

fn padded(value: i64, width: usize) -> String {
    format!("{value:0width$}")
}

fn meridiem(moment: &NaiveDateTime, locale: Locale) -> String {
    let text = localized(moment, "%p", locale);
    if text.trim().is_empty() {
        if moment.hour() < 12 { "AM".to_owned() } else { "PM".to_owned() }
    } else {
        text
    }
}

pub fn format_pattern(moment: &NaiveDateTime, pattern: &str, locale_tag: &str) -> String {
    let locale = chrono_locale(locale_tag);
    let chars: Vec<char> = pattern.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    while index < chars.len() {
        let current = chars[index];
        if current == '\'' {
            if chars.get(index + 1) == Some(&'\'') {
                output.push('\'');
                index += 2;
                continue;
            }
            index += 1;
            while index < chars.len() {
                if chars[index] == '\'' {
                    if chars.get(index + 1) == Some(&'\'') {
                        output.push('\'');
                        index += 2;
                        continue;
                    }
                    index += 1;
                    break;
                }
                output.push(chars[index]);
                index += 1;
            }
            continue;
        }
        if !current.is_ascii_alphabetic() {
            output.push(current);
            index += 1;
            continue;
        }
        let mut count = 1;
        while chars.get(index + count) == Some(&current) {
            count += 1;
        }
        output.push_str(&format_field(moment, current, count, locale));
        index += count;
    }
    output.replace(['\u{202f}', '\u{a0}'], " ")
}

fn format_field(moment: &NaiveDateTime, letter: char, count: usize, locale: Locale) -> String {
    match letter {
        'G' => match count {
            1..=3 => "AD".to_owned(),
            4 => "Anno Domini".to_owned(),
            _ => "A".to_owned(),
        },
        'y' | 'Y' | 'u' => {
            let year = if letter == 'Y' { i64::from(moment.iso_week().year()) } else { i64::from(moment.year()) };
            if count == 2 { padded(year.rem_euclid(100), 2) } else { padded(year, count) }
        }
        'Q' | 'q' => {
            let quarter = i64::from((moment.month() - 1) / 3 + 1);
            match count {
                1 | 2 => padded(quarter, count),
                3 => format!("Q{quarter}"),
                _ => format!("{} quarter", ordinal(quarter)),
            }
        }
        'M' | 'L' => match count {
            1 | 2 => padded(i64::from(moment.month()), count),
            3 => localized(moment, "%b", locale),
            4 => localized(moment, "%B", locale),
            _ => first_chars(&localized(moment, "%B", locale), 1),
        },
        'w' => padded(i64::from(moment.iso_week().week()), count),
        'W' => padded(i64::from((moment.day() - 1) / 7 + 1), count),
        'd' => padded(i64::from(moment.day()), count),
        'D' => padded(i64::from(moment.ordinal()), count),
        'E' => weekday_name(moment, count, locale),
        'e' | 'c' => {
            if count < 3 {
                padded(i64::from(moment.weekday().num_days_from_monday()) + 1, count)
            } else {
                weekday_name(moment, count, locale)
            }
        }
        'a' | 'b' | 'B' => meridiem(moment, locale),
        'H' => padded(i64::from(moment.hour()), count),
        'h' => padded(i64::from((moment.hour() + 11) % 12 + 1), count),
        'K' => padded(i64::from(moment.hour() % 12), count),
        'k' => padded(i64::from((moment.hour() + 23) % 24 + 1), count),
        'm' => padded(i64::from(moment.minute()), count),
        's' => padded(i64::from(moment.second()), count),
        'S' => {
            let nanos = format!("{:09}", moment.nanosecond().min(999_999_999));
            let mut digits: String = nanos.chars().take(count).collect();
            while digits.len() < count {
                digits.push('0');
            }
            digits
        }
        'z' | 'v' | 'V' => {
            if letter == 'z' && count >= 4 {
                "Coordinated Universal Time".to_owned()
            } else {
                "UTC".to_owned()
            }
        }
        'Z' => match count {
            1..=3 => "+0000".to_owned(),
            4 => "GMT+00:00".to_owned(),
            _ => "Z".to_owned(),
        },
        'O' => if count == 4 { "GMT+00:00".to_owned() } else { "GMT".to_owned() },
        'X' => "Z".to_owned(),
        'x' => "+00".to_owned(),
        other => std::iter::repeat_n(other, count).collect(),
    }
}

fn weekday_name(moment: &NaiveDateTime, count: usize, locale: Locale) -> String {
    match count {
        1..=3 => localized(moment, "%a", locale),
        4 => localized(moment, "%A", locale),
        5 => first_chars(&localized(moment, "%A", locale), 1),
        _ => first_chars(&localized(moment, "%A", locale), 2),
    }
}

fn ordinal(value: i64) -> String {
    match value {
        1 => "1st".to_owned(),
        2 => "2nd".to_owned(),
        3 => "3rd".to_owned(),
        other => format!("{other}th"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference_moment() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2023, 9, 6).unwrap().and_hms_opt(17, 36, 49).unwrap()
    }

    #[test]
    fn english_presets_match_babel() {
        let moment = reference_moment();
        assert_eq!(format_date(&moment, "short", "en_US"), "9/6/23");
        assert_eq!(format_date(&moment, "medium", "en_US"), "Sep 6, 2023");
        assert_eq!(format_date(&moment, "long", "en_US"), "September 6, 2023");
        assert_eq!(format_date(&moment, "full", "en_US"), "Wednesday, September 6, 2023");
        assert_eq!(format_time(&moment, "short", "en_US"), "5:36 PM");
        assert_eq!(format_time(&moment, "medium", "en_US"), "5:36:49 PM");
        assert_eq!(format_time(&moment, "long", "en_US"), "5:36:49 PM UTC");
        assert_eq!(format_time(&moment, "full", "en_US"), "5:36:49 PM Coordinated Universal Time");
    }

    #[test]
    fn custom_patterns_match_babel() {
        let moment = reference_moment();
        assert_eq!(format_date(&moment, "yyyy.MM.dd", "en_US"), "2023.09.06");
        assert_eq!(format_date(&moment, "MM/dd/yyyy", "en_US"), "09/06/2023");
        assert_eq!(format_time(&moment, "HH:mm:ss zzz", "en_US"), "17:36:49 UTC");
        assert_eq!(format_time(&moment, "HH:mm:ss zzzz", "en_US"), "17:36:49 Coordinated Universal Time");
        assert_eq!(format_time(&moment, "h:mm a", "en_US"), "5:36 PM");
    }

    #[test]
    fn other_locales_use_translated_names() {
        let moment = reference_moment();
        assert_eq!(format_date(&moment, "full", "de_DE"), "Mittwoch, 6. September 2023");
        assert_eq!(format_time(&moment, "short", "de"), "17:36");
    }

    #[test]
    fn normalizes_locale_names() {
        assert_eq!(normalize_locale("uk-UA"), "uk_UA");
        assert_eq!(normalize_locale("en_US.UTF-8"), "en_US");
        assert_eq!(normalize_locale("C"), "en_US");
    }
}
