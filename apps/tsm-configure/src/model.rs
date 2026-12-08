// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use anyhow::Result;
use serde_yaml_ng::Value;
use tsm_core::config_file::ConfigFile;
use tsm_core::theme::{ValueExt, DEFAULT_DISPLAY_SIZE};
use tsm_core::{AppConfig, DisplayRevision, HwSensors};

pub const TURING_MODEL: &str = "Turing Smart Screen";
pub const USBPCMONITOR_MODEL: &str = "UsbPCMonitor";
pub const XUANFANG_MODEL: &str = "XuanFang rev. B & flagship";
pub const KIPYE_MODEL: &str = "Kipye Qiye Smart Display";
pub const WEACT_MODEL: &str = "WeAct Studio Display FS V1";
pub const SIMULATED_MODEL: &str = "Simulated screen";

pub const MODELS: [&str; 6] =
    [TURING_MODEL, USBPCMONITOR_MODEL, XUANFANG_MODEL, KIPYE_MODEL, WEACT_MODEL, SIMULATED_MODEL];

const LEGACY_SIZE_2_1: &str = "2.1\"";
const LEGACY_SIZE_2_8: &str = "2.8\"";
const LEGACY_SIZE_9_2: &str = "9.2\"";
pub const SIZE_0_96: &str = "0.96\"";
pub const SIZE_2_X: &str = "2.1\" / 2.8\"";
pub const SIZE_2_8_NEWREV: &str = "2.8\" round (V1.X new HW rev.)";
pub const SIZE_3_5: &str = "3.5\"";
pub const SIZE_4_6: &str = "4.6\"";
pub const SIZE_5: &str = "5\"";
pub const SIZE_5_2: &str = "5.2\"";
pub const SIZE_8: &str = "8\"";
pub const SIZE_8_8: &str = "8.8\"";
pub const SIZE_8_8_NEWREV: &str = "8.8\" / 9.2\" (V1.X new HW rev.)";
pub const SIZE_12_3: &str = "12.3\"";

pub const SIZES: [&str; 11] = [
    SIZE_0_96, SIZE_2_X, SIZE_2_8_NEWREV, SIZE_3_5, SIZE_4_6, SIZE_5, SIZE_5_2, SIZE_8, SIZE_8_8,
    SIZE_8_8_NEWREV, SIZE_12_3,
];

use DisplayRevision as R;

const MODEL_AND_SIZE_TO_REVISION: &[(&str, &str, DisplayRevision)] = &[
    (KIPYE_MODEL, SIZE_3_5, R::D),
    (TURING_MODEL, SIZE_2_X, R::C),
    (TURING_MODEL, SIZE_3_5, R::A),
    (TURING_MODEL, SIZE_4_6, R::TuringUsb),
    (TURING_MODEL, SIZE_5_2, R::TuringUsb),
    (TURING_MODEL, SIZE_5, R::C),
    (TURING_MODEL, SIZE_8, R::TuringUsb),
    (TURING_MODEL, SIZE_8_8, R::C),
    (TURING_MODEL, SIZE_8_8_NEWREV, R::TuringUsb),
    (TURING_MODEL, SIZE_12_3, R::TuringUsb),
    (TURING_MODEL, SIZE_2_8_NEWREV, R::TuringUsb),
    (USBPCMONITOR_MODEL, SIZE_3_5, R::A),
    (USBPCMONITOR_MODEL, SIZE_5, R::A),
    (WEACT_MODEL, SIZE_0_96, R::WeActB),
    (WEACT_MODEL, SIZE_3_5, R::WeActA),
    (XUANFANG_MODEL, SIZE_3_5, R::B),
    (SIMULATED_MODEL, SIZE_0_96, R::Simulated),
    (SIMULATED_MODEL, SIZE_2_X, R::Simulated),
    (SIMULATED_MODEL, SIZE_3_5, R::Simulated),
    (SIMULATED_MODEL, SIZE_4_6, R::Simulated),
    (SIMULATED_MODEL, SIZE_5, R::Simulated),
    (SIMULATED_MODEL, SIZE_5_2, R::Simulated),
    (SIMULATED_MODEL, SIZE_8, R::Simulated),
    (SIMULATED_MODEL, SIZE_8_8, R::Simulated),
];

const REVISION_AND_SIZE_TO_MODEL: &[(DisplayRevision, &str, &str)] = &[
    (R::A, SIZE_3_5, TURING_MODEL),
    (R::A, SIZE_5, USBPCMONITOR_MODEL),
    (R::B, SIZE_3_5, XUANFANG_MODEL),
    (R::C, SIZE_2_X, TURING_MODEL),
    (R::C, SIZE_5, TURING_MODEL),
    (R::C, SIZE_8_8, TURING_MODEL),
    (R::D, SIZE_3_5, KIPYE_MODEL),
    (R::TuringUsb, SIZE_4_6, TURING_MODEL),
    (R::TuringUsb, SIZE_5_2, TURING_MODEL),
    (R::TuringUsb, SIZE_8, TURING_MODEL),
    (R::TuringUsb, SIZE_8_8, TURING_MODEL),
    (R::TuringUsb, SIZE_8_8_NEWREV, TURING_MODEL),
    (R::TuringUsb, SIZE_12_3, TURING_MODEL),
    (R::TuringUsb, SIZE_2_8_NEWREV, TURING_MODEL),
    (R::WeActA, SIZE_3_5, WEACT_MODEL),
    (R::WeActB, SIZE_0_96, WEACT_MODEL),
    (R::Simulated, SIZE_0_96, SIMULATED_MODEL),
    (R::Simulated, SIZE_2_X, SIMULATED_MODEL),
    (R::Simulated, SIZE_3_5, SIMULATED_MODEL),
    (R::Simulated, SIZE_4_6, SIMULATED_MODEL),
    (R::Simulated, SIZE_5, SIMULATED_MODEL),
    (R::Simulated, SIZE_5_2, SIMULATED_MODEL),
    (R::Simulated, SIZE_8, SIMULATED_MODEL),
    (R::Simulated, SIZE_8_8, SIMULATED_MODEL),
];

pub const HW_SENSORS: [(HwSensors, &str); 5] = [
    (HwSensors::Auto, "Automatic"),
    (HwSensors::Lhm, "LibreHardwareMonitor (admin.)"),
    (HwSensors::Python, "Native libraries"),
    (HwSensors::Stub, "Fake random data"),
    (HwSensors::Static, "Fake static data"),
];

pub const WEATHER_UNITS: [(&str, &str); 3] =
    [("metric", "metric - °C"), ("imperial", "imperial - °F"), ("standard", "standard - °K")];

pub const WEATHER_LANGUAGES: &[(&str, &str)] = &[
    ("af", "Afrikaans"), ("al", "Albanian"), ("ar", "Arabic"), ("az", "Azerbaijani"), ("eu", "Basque"),
    ("be", "Belarusian"), ("bg", "Bulgarian"), ("ca", "Catalan"), ("zh_cn", "Chinese Simplified"),
    ("zh_tw", "Chinese Traditional"), ("hr", "Croatian"), ("cz", "Czech"), ("da", "Danish"), ("nl", "Dutch"),
    ("en", "English"), ("fi", "Finnish"), ("fr", "French"), ("gl", "Galician"), ("de", "German"), ("el", "Greek"),
    ("he", "Hebrew"), ("hi", "Hindi"), ("hu", "Hungarian"), ("is", "Icelandic"), ("id", "Indonesian"),
    ("it", "Italian"), ("ja", "Japanese"), ("kr", "Korean"), ("ku", "Kurmanji (Kurdish)"), ("la", "Latvian"),
    ("lt", "Lithuanian"), ("mk", "Macedonian"), ("no", "Norwegian"), ("fa", "Persian (Farsi)"), ("pl", "Polish"),
    ("pt", "Portuguese"), ("pt_br", "Português Brasil"), ("ro", "Romanian"), ("ru", "Russian"), ("sr", "Serbian"),
    ("sk", "Slovak"), ("sl", "Slovenian"), ("sp", "Spanish"), ("sv", "Swedish"), ("th", "Thai"), ("tr", "Turkish"),
    ("ua", "Ukrainian"), ("vi", "Vietnamese"), ("zu", "Zulu"),
];

pub fn revision_for(model: &str, size: &str) -> Option<DisplayRevision> {
    MODEL_AND_SIZE_TO_REVISION
        .iter()
        .find(|(m, s, _)| *m == model && *s == size)
        .map(|(_, _, revision)| *revision)
}

pub fn sizes_for_model(model: &str) -> Vec<&'static str> {
    SIZES.iter().copied().filter(|size| revision_for(model, size).is_some()).collect()
}

pub fn model_for(revision: DisplayRevision, size: &str) -> &'static str {
    REVISION_AND_SIZE_TO_MODEL
        .iter()
        .find(|(r, s, _)| *r == revision && *s == size)
        .map(|(_, _, model)| *model)
        .unwrap_or(TURING_MODEL)
}

pub fn ui_size_for(theme_size: &str, revision: DisplayRevision) -> &'static str {
    let size = match theme_size {
        LEGACY_SIZE_2_1 | LEGACY_SIZE_2_8 => SIZE_2_X,
        LEGACY_SIZE_9_2 => SIZE_8_8_NEWREV,
        other => SIZES.iter().copied().find(|size| *size == other).unwrap_or(SIZE_3_5),
    };
    match (size, revision) {
        (SIZE_8_8, R::TuringUsb) => SIZE_8_8_NEWREV,
        (SIZE_2_X, R::TuringUsb) => SIZE_2_8_NEWREV,
        _ => size,
    }
}

pub fn theme_sizes_for(ui_size: &str) -> Vec<&'static str> {
    match ui_size {
        SIZE_2_X | SIZE_2_8_NEWREV => vec![LEGACY_SIZE_2_1, LEGACY_SIZE_2_8],
        SIZE_8_8 | SIZE_8_8_NEWREV => vec![SIZE_8_8, LEGACY_SIZE_9_2],
        other => SIZES.iter().copied().filter(|size| *size == other).collect(),
    }
}

#[derive(Debug, Clone)]
pub struct ThemeInfo {
    pub name: String,
    pub size: String,
    pub author: Option<String>,
}

pub fn scan_themes(themes_dir: &Path) -> Vec<ThemeInfo> {
    tsm_core::Theme::list(themes_dir)
        .into_iter()
        .filter_map(|name| {
            let text = std::fs::read_to_string(themes_dir.join(&name).join("theme.yaml")).ok()?;
            let data: Value = serde_yaml_ng::from_str(&text).ok()?;
            Some(ThemeInfo {
                size: data["display"]["DISPLAY_SIZE"].str_or(DEFAULT_DISPLAY_SIZE).to_owned(),
                author: data["author"].as_str().map(str::to_owned),
                name,
            })
        })
        .collect()
}

pub fn themes_for_size<'a>(themes: &'a [ThemeInfo], ui_size: &str) -> Vec<&'a ThemeInfo> {
    let sizes = theme_sizes_for(ui_size);
    themes.iter().filter(|theme| sizes.contains(&theme.size.as_str())).collect()
}

pub fn shows_brightness_warning(model: &str, size: &str, brightness: u8) -> bool {
    brightness > 50 && model == TURING_MODEL && size == SIZE_3_5
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub model: String,
    pub size: String,
    pub com_port: Option<String>,
    pub reverse: bool,
    pub brightness: u8,
    pub off_when_locked: bool,
    pub theme: String,
    pub hw_sensors: HwSensors,
    pub ethernet: Option<String>,
    pub wifi: Option<String>,
    pub cpu_fan: Option<String>,
    pub ping: String,
    pub weather_api_key: String,
    pub weather_latitude: String,
    pub weather_longitude: String,
    pub weather_units: String,
    pub weather_language: String,
}

impl Settings {
    pub fn from_config(config: &AppConfig, themes: &[ThemeInfo]) -> Self {
        let theme_size = themes
            .iter()
            .find(|theme| theme.name == config.config.theme)
            .map(|theme| theme.size.clone())
            .unwrap_or_else(|| DEFAULT_DISPLAY_SIZE.to_owned());
        let revision = config.display.revision;
        let size = ui_size_for(&theme_size, revision);
        let model = model_for(revision, size);
        let theme = if themes.iter().any(|theme| theme.name == config.config.theme) {
            config.config.theme.clone()
        } else {
            themes_for_size(themes, SIZE_3_5).first().map(|theme| theme.name.clone()).unwrap_or_default()
        };
        let optional = |value: &str| (!value.is_empty()).then(|| value.to_owned());
        Self {
            model: model.to_owned(),
            size: size.to_owned(),
            com_port: (!config.is_auto_com_port()).then(|| config.config.com_port.clone()),
            reverse: config.display.display_reverse,
            brightness: config.display.brightness.min(100),
            off_when_locked: config.display.off_when_locked,
            theme,
            hw_sensors: config.config.hw_sensors,
            ethernet: optional(&config.config.eth),
            wifi: optional(&config.config.wlo),
            cpu_fan: (!config.config.cpu_fan.eq_ignore_ascii_case("AUTO")).then(|| config.config.cpu_fan.clone()),
            ping: config.config.ping.clone(),
            weather_api_key: config.config.weather_api_key.clone(),
            weather_latitude: config.config.weather_latitude.to_string(),
            weather_longitude: config.config.weather_longitude.to_string(),
            weather_units: config.config.weather_units.clone(),
            weather_language: config.config.weather_language.clone(),
        }
    }

    pub fn revision(&self) -> Option<DisplayRevision> {
        revision_for(&self.model, &self.size)
    }

    pub fn is_simulated(&self) -> bool {
        self.model == SIMULATED_MODEL
    }

    pub fn write_to(&self, file: &mut ConfigFile) -> Result<()> {
        let revision = self.revision().ok_or_else(|| {
            anyhow::anyhow!("{} is not available in size {}", self.model, self.size)
        })?;
        if !validate_coordinate(&self.weather_latitude, 90.0) {
            anyhow::bail!("Latitude must be a number between -90 and 90");
        }
        if !validate_coordinate(&self.weather_longitude, 180.0) {
            anyhow::bail!("Longitude must be a number between -180 and 180");
        }
        file.set_bare("config", "COM_PORT", quoted(self.com_port.as_deref().unwrap_or("AUTO")));
        file.set_str("config", "THEME", &self.theme);
        file.set_bare("config", "HW_SENSORS", self.hw_sensors.as_config_str());
        file.set_str("config", "ETH", self.ethernet.as_deref().unwrap_or(""));
        file.set_str("config", "WLO", self.wifi.as_deref().unwrap_or(""));
        file.set_bare("config", "CPU_FAN", self.cpu_fan.as_deref().unwrap_or("AUTO"));
        file.set_bare("config", "PING", &self.ping);
        file.set_str("config", "WEATHER_API_KEY", &self.weather_api_key);
        file.set_bare("config", "WEATHER_LATITUDE", number_or(&self.weather_latitude, 45.75));
        file.set_bare("config", "WEATHER_LONGITUDE", number_or(&self.weather_longitude, 4.85));
        file.set_bare("config", "WEATHER_UNITS", &self.weather_units);
        file.set_bare("config", "WEATHER_LANGUAGE", &self.weather_language);
        file.set_bare("display", "REVISION", revision.as_config_str());
        file.set_bare("display", "BRIGHTNESS", self.brightness);
        file.set_bare("display", "OFF_WHEN_LOCKED", self.off_when_locked);
        file.set_bare("display", "DISPLAY_REVERSE", self.reverse);
        AppConfig::parse(file.text())?;
        Ok(())
    }
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

fn number_or(text: &str, default: f64) -> f64 {
    text.trim().parse().unwrap_or(default)
}

pub fn validate_coordinate(text: &str, limit: f64) -> bool {
    text.trim().parse::<f64>().is_ok_and(|value| value.abs() <= limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revision_mapping_round_trips() {
        for (model, size, revision) in MODEL_AND_SIZE_TO_REVISION {
            assert_eq!(revision_for(model, size), Some(*revision));
        }
        assert_eq!(model_for(R::A, SIZE_3_5), TURING_MODEL);
        assert_eq!(model_for(R::A, SIZE_5), USBPCMONITOR_MODEL);
        assert_eq!(sizes_for_model(XUANFANG_MODEL), vec![SIZE_3_5]);
    }

    #[test]
    fn legacy_theme_sizes_map_to_ui_sizes() {
        assert_eq!(ui_size_for("2.1\"", R::C), SIZE_2_X);
        assert_eq!(ui_size_for("2.8\"", R::TuringUsb), SIZE_2_8_NEWREV);
        assert_eq!(ui_size_for("9.2\"", R::TuringUsb), SIZE_8_8_NEWREV);
        assert_eq!(ui_size_for("8.8\"", R::TuringUsb), SIZE_8_8_NEWREV);
        assert_eq!(ui_size_for("8.8\"", R::C), SIZE_8_8);
    }

    #[test]
    fn saving_keeps_comments_and_parses() {
        let text = include_str!("../../../config.yaml");
        let config = AppConfig::parse(text).unwrap();
        let themes_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../res/themes");
        let themes = scan_themes(&themes_dir);
        let mut settings = Settings::from_config(&config, &themes);
        settings.brightness = 42;
        settings.com_port = Some("COM9".into());
        settings.ethernet = Some("Ethernet 2".into());
        let mut file = ConfigFile::from_text(text);
        settings.write_to(&mut file).unwrap();
        let saved = AppConfig::parse(file.text()).unwrap();
        assert_eq!(saved.display.brightness, 42);
        assert_eq!(saved.config.com_port, "COM9");
        assert_eq!(saved.config.eth, "Ethernet 2");
        assert!(file.text().contains("# Display revision:"));
        assert_eq!(Settings::from_config(&saved, &themes), settings);
    }
}
