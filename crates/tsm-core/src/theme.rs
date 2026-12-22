// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_yaml_ng::{Mapping, Value};

use crate::color::{parse_color, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Portrait = 0,
    ReversePortrait = 1,
    Landscape = 2,
    ReverseLandscape = 3,
}

impl Orientation {
    pub fn is_landscape(self) -> bool {
        matches!(self, Self::Landscape | Self::ReverseLandscape)
    }
}

const FALLBACK_FONT: &str = "roboto/Roboto-Regular.ttf";

pub const DEFAULT_DISPLAY_SIZE: &str = "3.5\"";

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub dir: PathBuf,
    pub data: Value,
}

impl Theme {
    pub fn load(name: &str) -> Result<Self> {
        Self::load_dir(&crate::paths::theme_dir(name), &crate::paths::themes_dir())
    }

    pub fn load_from(themes_dir: &Path, name: &str) -> Result<Self> {
        Self::load_dir(&themes_dir.join(name), themes_dir)
    }

    pub fn load_dir(dir: &Path, defaults_dir: &Path) -> Result<Self> {
        let name = dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let theme_file = dir.join("theme.yaml");
        tracing::info!("Loading theme {name} from {}", theme_file.display());
        let mut data = read_yaml(&theme_file)?;
        let defaults = read_yaml(&defaults_dir.join("default.yaml"))?;
        if data.is_null() {
            data = Value::Mapping(Mapping::new());
        }
        copy_default(&defaults, &mut data);
        let theme = Self { name, dir: dir.to_path_buf(), data };
        for font in theme.missing_fonts() {
            tracing::warn!("Font {font} of theme {} is missing, using {FALLBACK_FONT} instead", theme.name);
        }
        Ok(theme)
    }

    pub fn list_all() -> Vec<String> {
        let mut names = Self::list(&crate::paths::user_themes_dir());
        for name in Self::list(&crate::paths::themes_dir()) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    pub fn list(themes_dir: &Path) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(themes_dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("theme.yaml").is_file())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        names
    }

    pub fn display(&self) -> &Value {
        &self.data["display"]
    }

    pub fn display_size(&self) -> String {
        self.display()["DISPLAY_SIZE"]
            .as_str()
            .unwrap_or(DEFAULT_DISPLAY_SIZE)
            .to_owned()
    }

    pub fn has_valid_display_size(&self) -> bool {
        display_size_pixels(self.display()["DISPLAY_SIZE"].as_str().unwrap_or("")).is_some()
    }

    pub fn size_pixels(&self) -> (u32, u32) {
        display_size_pixels(&self.display_size()).unwrap_or((320, 480))
    }

    pub fn orientation(&self, reverse: bool) -> Orientation {
        let landscape = self.display()["DISPLAY_ORIENTATION"].as_str() == Some("landscape");
        match (landscape, reverse) {
            (false, false) => Orientation::Portrait,
            (false, true) => Orientation::ReversePortrait,
            (true, false) => Orientation::Landscape,
            (true, true) => Orientation::ReverseLandscape,
        }
    }

    pub fn rgb_led(&self) -> Option<Rgb> {
        let value = &self.display()["DISPLAY_RGB_LED"];
        if value.is_null() {
            return None;
        }
        parse_color(value).ok()
    }

    pub fn author(&self) -> Option<&str> {
        self.data["author"].as_str()
    }

    pub fn stats(&self) -> &Value {
        &self.data["STATS"]
    }

    pub fn file(&self, relative: &str) -> PathBuf {
        self.dir.join(relative)
    }

    pub fn find_font(&self, relative: &str) -> Option<PathBuf> {
        [self.dir.join("fonts"), self.dir.clone(), crate::paths::fonts_dir()]
            .into_iter()
            .map(|folder| folder.join(relative))
            .find(|path| path.is_file())
    }

    pub fn font(&self, relative: &str) -> PathBuf {
        self.find_font(relative).unwrap_or_else(|| crate::paths::fonts_dir().join(FALLBACK_FONT))
    }

    pub fn missing_fonts(&self) -> Vec<String> {
        self.referenced(&["FONT", "AXIS_FONT"]).into_iter().filter(|font| self.find_font(font).is_none()).collect()
    }

    pub fn referenced(&self, keys: &[&str]) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        collect_shown_strings(&self.data, keys, &mut found);
        found
    }

    pub fn preview_file(&self) -> PathBuf {
        self.dir.join("preview.png")
    }
}

fn collect_shown_strings(value: &Value, keys: &[&str], found: &mut BTreeSet<String>) {
    let Value::Mapping(entries) = value else {
        return;
    };
    if entries.get("SHOW").is_some_and(|show| !show.bool_or(false)) {
        return;
    }
    for (key, child) in entries {
        match (key.as_str(), child.as_str()) {
            (Some(key), Some(text)) if keys.contains(&key) && !text.is_empty() => {
                found.insert(text.to_owned());
            }
            _ => collect_shown_strings(child, keys, found),
        }
    }
}

pub fn display_size_pixels(size: &str) -> Option<(u32, u32)> {
    Some(match size {
        "0.96\"" => (80, 160),
        "2.1\"" | "2.8\"" => (480, 480),
        "3.5\"" => (320, 480),
        "4.6\"" => (320, 960),
        "5\"" => (480, 800),
        "5.2\"" => (720, 1280),
        "8\"" => (800, 1280),
        "8.8\"" | "9.2\"" => (480, 1920),
        "12.3\"" => (720, 1920),
        _ => return None,
    })
}

fn read_yaml(path: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("Theme file not found: {}", path.display()))?;
    serde_yaml_ng::from_str(text.trim_start_matches('\u{feff}')).with_context(|| format!("Theme file contains errors: {}", path.display()))
}

pub fn copy_default(defaults: &Value, target: &mut Value) {
    let (Value::Mapping(defaults), Value::Mapping(target)) = (defaults, target) else {
        return;
    };
    for (key, default_value) in defaults {
        if !target.contains_key(key) {
            target.insert(key.clone(), default_value.clone());
        }
        if default_value.is_mapping()
            && let Some(child) = target.get_mut(key) {
                copy_default(default_value, child);
            }
    }
}

pub trait ValueExt {
    fn bool_or(&self, default: bool) -> bool;
    fn i64_or(&self, default: i64) -> i64;
    fn f64_or(&self, default: f64) -> f64;
    fn str_or<'a>(&'a self, default: &'a str) -> &'a str;
    fn color_or(&self, default: Rgb) -> Rgb;
    fn optional_color(&self) -> Option<Rgb>;
}

impl ValueExt for Value {
    fn bool_or(&self, default: bool) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::String(s) => matches!(s.to_ascii_lowercase().as_str(), "true" | "yes" | "on" | "1"),
            Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(default),
            _ => default,
        }
    }

    fn i64_or(&self, default: i64) -> i64 {
        match self {
            Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(default),
            Value::String(s) => s.trim().parse().unwrap_or(default),
            _ => default,
        }
    }

    fn f64_or(&self, default: f64) -> f64 {
        match self {
            Value::Number(n) => n.as_f64().unwrap_or(default),
            Value::String(s) => s.trim().parse().unwrap_or(default),
            _ => default,
        }
    }

    fn str_or<'a>(&'a self, default: &'a str) -> &'a str {
        self.as_str().unwrap_or(default)
    }

    fn color_or(&self, default: Rgb) -> Rgb {
        self.optional_color().unwrap_or(default)
    }

    fn optional_color(&self) -> Option<Rgb> {
        if self.is_null() {
            return None;
        }
        parse_color(self).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn themes_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../res/themes")
    }

    #[test]
    fn every_bundled_theme_loads() {
        let dir = themes_dir();
        let names = Theme::list(&dir);
        assert!(names.len() > 50, "found {} themes", names.len());
        for name in names {
            let theme = Theme::load_from(&dir, &name).unwrap_or_else(|e| panic!("{name}: {e:#}"));
            assert!(theme.stats()["CPU"]["PERCENTAGE"].is_mapping(), "{name} misses defaults");
        }
    }
}
