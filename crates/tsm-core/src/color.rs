// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::{bail, Context, Result};
use serde_yaml_ng::Value;

pub type Rgb = (u8, u8, u8);

pub fn parse_color(value: &Value) -> Result<Rgb> {
    match value {
        Value::Sequence(items) => {
            if items.len() != 3 {
                bail!("RGB color must have 3 values");
            }
            let channel = |item: &Value| -> Result<u8> {
                item.as_i64()
                    .or_else(|| item.as_f64().map(|f| f as i64))
                    .map(|v| v.clamp(0, 255) as u8)
                    .context("RGB channel must be a number")
            };
            Ok((channel(&items[0])?, channel(&items[1])?, channel(&items[2])?))
        }
        Value::String(text) => parse_color_str(text),
        _ => bail!("Color must be either an RGB tuple or a string"),
    }
}

pub fn parse_color_str(text: &str) -> Result<Rgb> {
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() == 3 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            parts[0].trim().parse::<i64>(),
            parts[1].trim().parse::<i64>(),
            parts[2].trim().parse::<i64>(),
        ) {
            return Ok((clamp(r), clamp(g), clamp(b)));
        }
    }
    parse_css_color(text.trim()).with_context(|| format!("Unknown color '{text}'"))
}

fn clamp(v: i64) -> u8 {
    v.clamp(0, 255) as u8
}

fn parse_css_color(text: &str) -> Option<Rgb> {
    let lower = text.to_ascii_lowercase();
    if let Some(hex) = lower.strip_prefix('#') {
        let digits: Vec<u8> = hex
            .chars()
            .map(|c| c.to_digit(16).map(|d| d as u8))
            .collect::<Option<_>>()?;
        return match digits.len() {
            3 | 4 => Some((digits[0] * 17, digits[1] * 17, digits[2] * 17)),
            6 | 8 => Some((
                digits[0] * 16 + digits[1],
                digits[2] * 16 + digits[3],
                digits[4] * 16 + digits[5],
            )),
            _ => None,
        };
    }
    if let Some(args) = lower.strip_prefix("rgb(").or_else(|| lower.strip_prefix("rgba(")) {
        let values: Vec<i64> = args
            .trim_end_matches(')')
            .split(',')
            .take(3)
            .map(|v| v.trim().trim_end_matches('%').parse::<f64>().ok().map(|f| f as i64))
            .collect::<Option<_>>()?;
        if values.len() == 3 {
            return Some((clamp(values[0]), clamp(values[1]), clamp(values[2])));
        }
        return None;
    }
    NAMED_COLORS
        .iter()
        .find(|(name, _)| *name == lower)
        .map(|(_, rgb)| *rgb)
}

const NAMED_COLORS: &[(&str, Rgb)] = &[
    ("black", (0, 0, 0)),
    ("white", (255, 255, 255)),
    ("red", (255, 0, 0)),
    ("lime", (0, 255, 0)),
    ("green", (0, 128, 0)),
    ("blue", (0, 0, 255)),
    ("yellow", (255, 255, 0)),
    ("cyan", (0, 255, 255)),
    ("aqua", (0, 255, 255)),
    ("magenta", (255, 0, 255)),
    ("fuchsia", (255, 0, 255)),
    ("silver", (192, 192, 192)),
    ("gray", (128, 128, 128)),
    ("grey", (128, 128, 128)),
    ("darkgray", (169, 169, 169)),
    ("darkgrey", (169, 169, 169)),
    ("lightgray", (211, 211, 211)),
    ("lightgrey", (211, 211, 211)),
    ("maroon", (128, 0, 0)),
    ("olive", (128, 128, 0)),
    ("purple", (128, 0, 128)),
    ("teal", (0, 128, 128)),
    ("navy", (0, 0, 128)),
    ("orange", (255, 165, 0)),
    ("pink", (255, 192, 203)),
    ("brown", (165, 42, 42)),
    ("gold", (255, 215, 0)),
    ("violet", (238, 130, 238)),
    ("indigo", (75, 0, 130)),
    ("transparent", (0, 0, 0)),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_formats() {
        assert_eq!(parse_color_str("255, 0, 10").unwrap(), (255, 0, 10));
        assert_eq!(parse_color_str("#ff8000").unwrap(), (255, 128, 0));
        assert_eq!(parse_color_str("#fff").unwrap(), (255, 255, 255));
        assert_eq!(parse_color_str("White").unwrap(), (255, 255, 255));
        assert_eq!(parse_color_str("rgb(1, 2, 3)").unwrap(), (1, 2, 3));
        let seq = serde_yaml_ng::from_str::<Value>("[1, 2, 3]").unwrap();
        assert_eq!(parse_color(&seq).unwrap(), (1, 2, 3));
    }
}
