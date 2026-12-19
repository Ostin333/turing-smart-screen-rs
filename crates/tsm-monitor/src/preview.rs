// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use image::RgbImage;
use tsm_core::{AppConfig, DisplayRevision, HwSensors, Theme};
use tsm_lcd::Lcd;
use tsm_lcd::drivers::simulated::Simulated;

use crate::display;
use crate::scheduler::Monitor;

pub fn preview_config(config: &AppConfig, theme_name: &str) -> AppConfig {
    let mut preview = config.clone();
    preview.config.theme = theme_name.to_owned();
    preview.config.hw_sensors = HwSensors::Static;
    preview.display.revision = DisplayRevision::Simulated;
    preview.config.wlo.clear();
    preview.config.eth.clear();
    preview
}

pub fn render_theme_preview(config: &AppConfig, theme: Arc<Theme>, scratch_file: &Path) -> Result<RgbImage> {
    let config = Arc::new(preview_config(config, &theme.name));
    let comm = Simulated::with_output(theme.size_pixels(), scratch_file.to_path_buf())?;
    let mut lcd = Lcd::new(Box::new(comm));
    display::initialize_display(&mut lcd, &config, &theme)?;
    display::display_static_images(&mut lcd, &theme)?;
    display::display_static_text(&mut lcd, &theme)?;
    let lcd = Arc::new(Mutex::new(lcd));
    let sensors: Arc<dyn tsm_sensors::Sensors> = Arc::from(tsm_sensors::create(HwSensors::Static));
    Monitor::run_enabled_jobs_once(lcd, config, theme, sensors);
    let rendered = image::open(scratch_file)
        .with_context(|| format!("Cannot read rendered preview {}", scratch_file.display()))?
        .to_rgb8();
    Ok(rendered)
}
