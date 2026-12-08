// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use image::{imageops, DynamicImage, RgbaImage};
use tsm_core::{paths, AppConfig, Theme};

const CIRCULAR_DISPLAY_SIZE: &str = "2.1\"";
const DEFAULT_LED_COLOR: (u8, u8, u8) = (255, 255, 255);

pub struct RenderedTheme {
    pub image: RgbaImage,
    pub led_color: (u8, u8, u8),
    pub display_size: String,
    pub author: Option<String>,
}

pub fn theme_file(theme_name: &str) -> PathBuf {
    paths::themes_dir().join(theme_name).join("theme.yaml")
}

pub fn render(
    config: &AppConfig,
    theme_name: &str,
    scratch_file: &Path,
    save_preview: bool,
    is_latest: impl Fn() -> bool,
) -> Result<RenderedTheme> {
    let theme = Arc::new(Theme::load(theme_name)?);
    let rendered = tsm_monitor::preview::render_theme_preview(config, Arc::clone(&theme), scratch_file)?;
    if save_preview && is_latest() {
        rendered
            .save(theme.preview_file())
            .with_context(|| format!("Cannot update {}", theme.preview_file().display()))?;
    }
    let mut image = DynamicImage::ImageRgb8(rendered).to_rgba8();
    let display_size = theme.display_size();
    if display_size == CIRCULAR_DISPLAY_SIZE {
        apply_circular_mask(&mut image);
    }
    Ok(RenderedTheme {
        image,
        led_color: theme.rgb_led().unwrap_or(DEFAULT_LED_COLOR),
        display_size,
        author: theme.author().map(str::to_owned),
    })
}

fn apply_circular_mask(image: &mut RgbaImage) {
    let mask_file = paths::res_dir().join("backgrounds").join("circular-mask.png");
    match image::open(&mask_file) {
        Ok(mask) => imageops::overlay(image, &mask.to_rgba8(), 0, 0),
        Err(error) => tracing::warn!("Cannot open {}: {error}", mask_file.display()),
    }
}

pub fn error_image() -> Option<RgbaImage> {
    image::open(paths::res_dir().join("docs").join("error-in-theme.png")).ok().map(|image| image.to_rgba8())
}
