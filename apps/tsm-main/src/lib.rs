// SPDX-License-Identifier: GPL-3.0-or-later
mod app;
mod commands;
mod platform;
mod tray;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use clap::Parser;
use single_instance::SingleInstance;
#[cfg(windows)]
use single_instance::error::SingleInstanceError;
use tsm_core::{AppConfig, Theme};
use tsm_lcd::Lcd;
use tsm_monitor::{Monitor, display};

use crate::app::App;

#[derive(Parser)]
#[command(name = "TuringSystemMonitor", about = "Turing System Monitor")]
struct Cli {
    #[arg(
        short = 't',
        long = "theme-screenshots",
        value_name = "N",
        help = "Run n iterations in automated mode to generate themes screenshots."
    )]
    theme_screenshots: Option<u32>,
}

#[cfg(windows)]
const ACCESS_DENIED: u32 = 5;

fn instance_name() -> String {
    let mut hasher = DefaultHasher::new();
    tsm_core::paths::program_dir().hash(&mut hasher);
    format!("turing-system-monitor-{:016x}", hasher.finish())
}

fn load_and_prepare(config: &Arc<AppConfig>, theme: &Theme) -> Result<Arc<Mutex<Lcd>>> {
    let mut lcd = display::create_lcd(config, theme).context("Cannot create display")?;
    tracing::info!("Initialize display");
    display::initialize_display(&mut lcd, config, theme)?;
    display::display_static_images(&mut lcd, theme)?;
    display::display_static_text(&mut lcd, theme)?;
    Ok(Arc::new(Mutex::new(lcd)))
}

fn run(cli: &Cli) -> Result<()> {
    let config = Arc::new(AppConfig::load_default()?);
    let theme = Arc::new(Theme::load(&config.config.theme)?);
    let sensors: Arc<dyn tsm_sensors::Sensors> = Arc::from(tsm_sensors::create(config.config.hw_sensors));
    let lcd = load_and_prepare(&config, &theme)?;

    if let Some(iterations) = cli.theme_screenshots.filter(|iterations| *iterations > 0) {
        tracing::info!("Theme screenshots mode enabled - program will run {iterations} iterations then close.");
        Monitor::run_iterations(Arc::clone(&lcd), config, theme, sensors, iterations);
        tracing::debug!("Finished theme generation, program will close.");
        let mut lcd = lcd.lock().unwrap_or_else(|e| e.into_inner());
        display::turn_off(&mut lcd)?;
        return Ok(());
    }

    let off_when_locked = config.display.off_when_locked;
    let monitor = Monitor::start(lcd, config, theme, sensors);
    let app = Arc::new(App::new(monitor, off_when_locked));
    commands::install_signal_handlers();
    let outcome = platform::run(Arc::clone(&app));
    app.clean_stop();
    outcome
}

pub fn run_monitor() -> ExitCode {
    let cli = Cli::parse();
    let _log_guard = tsm_core::logging::init();

    let instance = SingleInstance::new(&instance_name());
    let is_screenshot_run = cli.theme_screenshots.is_some_and(|iterations| iterations > 0);
    let already_running = match &instance {
        Ok(instance) => !instance.is_single(),
        #[cfg(windows)]
        Err(SingleInstanceError::MutexError(ACCESS_DENIED)) => true,
        Err(error) => {
            tracing::warn!("Cannot check for another running instance: {error}");
            false
        }
    };
    if already_running && !is_screenshot_run {
        tracing::info!("The system monitor is already running, opening the settings");
        if let Err(error) = tsm_core::launch::spawn(tsm_core::launch::Mode::Settings) {
            tracing::error!("{error:#}");
        }
        return ExitCode::SUCCESS;
    }

    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error:#}");
            ExitCode::FAILURE
        }
    }
}
