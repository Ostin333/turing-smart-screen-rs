// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    pub config: GeneralConfig,
    pub display: DisplayConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct GeneralConfig {
    #[serde(default = "auto")]
    pub com_port: String,
    pub theme: String,
    #[serde(default)]
    pub hw_sensors: HwSensors,
    #[serde(default, deserialize_with = "string_or_empty")]
    pub eth: String,
    #[serde(default, deserialize_with = "string_or_empty")]
    pub wlo: String,
    #[serde(default = "auto", deserialize_with = "string_or_auto")]
    pub cpu_fan: String,
    #[serde(default = "default_ping", deserialize_with = "string_or_default_ping")]
    pub ping: String,
    #[serde(default, deserialize_with = "string_or_empty")]
    pub weather_api_key: String,
    #[serde(default, deserialize_with = "lenient_number")]
    pub weather_latitude: f64,
    #[serde(default, deserialize_with = "lenient_number")]
    pub weather_longitude: f64,
    #[serde(default = "default_units")]
    pub weather_units: String,
    #[serde(default = "default_language")]
    pub weather_language: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct DisplayConfig {
    pub revision: DisplayRevision,
    #[serde(default = "default_brightness", deserialize_with = "lenient_number")]
    pub brightness: u8,
    #[serde(default)]
    pub display_reverse: bool,
    #[serde(default = "yes")]
    pub reset_on_startup: bool,
    #[serde(default)]
    pub off_when_locked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum DisplayRevision {
    A,
    B,
    C,
    D,
    #[serde(rename = "TUR_USB")]
    TuringUsb,
    #[serde(rename = "WEACT_A")]
    WeActA,
    #[serde(rename = "WEACT_B")]
    WeActB,
    #[serde(rename = "SIMU")]
    Simulated,
}

impl DisplayRevision {
    pub fn as_config_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::TuringUsb => "TUR_USB",
            Self::WeActA => "WEACT_A",
            Self::WeActB => "WEACT_B",
            Self::Simulated => "SIMU",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HwSensors {
    #[default]
    Auto,
    Python,
    Lhm,
    Stub,
    Static,
}

impl HwSensors {
    pub fn as_config_str(self) -> &'static str {
        match self {
            Self::Auto => "AUTO",
            Self::Python => "PYTHON",
            Self::Lhm => "LHM",
            Self::Stub => "STUB",
            Self::Static => "STATIC",
        }
    }
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("Cannot read configuration file {}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self> {
        serde_yaml_ng::from_str(text.trim_start_matches('\u{feff}')).context("Invalid configuration file")
    }

    pub fn load_default() -> Result<Self> {
        Self::load(&crate::paths::config_file())
    }

    pub fn is_auto_com_port(&self) -> bool {
        self.config.com_port.eq_ignore_ascii_case("AUTO")
    }
}

fn string_or_empty<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let value = Option::<serde_yaml_ng::Value>::deserialize(deserializer)?;
    Ok(match value {
        Some(serde_yaml_ng::Value::String(s)) => s,
        Some(serde_yaml_ng::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    })
}

fn lenient_number<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: std::str::FromStr + Default,
{
    let value = Option::<serde_yaml_ng::Value>::deserialize(deserializer)?;
    let text = match value {
        Some(serde_yaml_ng::Value::String(s)) => s,
        Some(serde_yaml_ng::Value::Number(n)) => n.to_string(),
        _ => return Ok(T::default()),
    };
    let text = text.trim();
    if text.is_empty() {
        return Ok(T::default());
    }
    text.parse::<T>().map_err(|_| serde::de::Error::custom(format!("invalid number {text:?}")))
}

fn string_or_auto<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    string_or_empty(deserializer).map(|value| if value.is_empty() { auto() } else { value })
}

fn string_or_default_ping<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    string_or_empty(deserializer).map(|value| if value.is_empty() { default_ping() } else { value })
}

fn auto() -> String {
    "AUTO".into()
}

fn default_ping() -> String {
    "8.8.8.8".into()
}

fn default_units() -> String {
    "metric".into()
}

fn default_language() -> String {
    "en".into()
}

fn default_brightness() -> u8 {
    20
}

fn yes() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repository_config() {
        let text = include_str!("../../../config.yaml");
        let config = AppConfig::parse(text).unwrap();
        assert!(!config.config.theme.is_empty());
        assert_eq!(config.config.hw_sensors, HwSensors::Auto);
    }

    #[test]
    fn accepts_quoted_and_empty_numbers() {
        let text = "config:\n  THEME: Test\n  WEATHER_LATITUDE: \"45.75\"\n  WEATHER_LONGITUDE:\n  PING: 1.1.1.1\ndisplay:\n  REVISION: A\n  BRIGHTNESS: \"70\"\n";
        let config = AppConfig::parse(text).unwrap();
        assert_eq!(config.config.weather_latitude, 45.75);
        assert_eq!(config.config.weather_longitude, 0.0);
        assert_eq!(config.display.brightness, 70);
        assert_eq!(config.config.ping, "1.1.1.1");
    }
}
