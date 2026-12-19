// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use tsm_core::{AppConfig, Theme};

const DEFAULT_CONFIG: &str = include_str!("../../../config.yaml");

fn main() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let (Some(theme_name), Some(output)) = (arguments.next(), arguments.next()) else {
        bail!("Usage: render_theme <theme folder name> <output.png>");
    };
    let output = PathBuf::from(output);
    let config = AppConfig::parse(DEFAULT_CONFIG).context("Built-in configuration is invalid")?;
    let theme = Arc::new(Theme::load(&theme_name)?);
    let scratch = std::env::temp_dir().join(format!("tsm-render-{}-{}.png", std::process::id(), theme_name.replace(' ', "_")));
    let image = tsm_monitor::preview::render_theme_preview(&config, theme, &scratch)?;
    let _ = std::fs::remove_file(&scratch);
    image.save(&output).with_context(|| format!("Cannot write {}", output.display()))?;
    println!("{}", output.display());
    Ok(())
}
