// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tsm_core::{AppConfig, HwSensors, Theme};
use tsm_lcd::Lcd;
use tsm_lcd::drivers::simulated::Simulated;
use tsm_monitor::{Monitor, display};

fn workspace_root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn monitor_draws_then_stops_promptly() {
    let themes = workspace_root().join("res/themes");
    let mut config = AppConfig::load(&workspace_root().join("config.yaml")).unwrap();
    config.config.hw_sensors = HwSensors::Static;
    let theme = Arc::new(Theme::load_from(&themes, "3.5inchTheme2").unwrap());
    let config = Arc::new(config);

    let output = std::env::temp_dir().join("tsm-monitor-lifecycle.png");
    let _ = std::fs::remove_file(&output);
    let comm = Simulated::with_output(theme.size_pixels(), output.clone()).unwrap();
    let mut lcd = Lcd::new(Box::new(comm));
    display::initialize_display(&mut lcd, &config, &theme).unwrap();
    let lcd = Arc::new(Mutex::new(lcd));

    let sensors: Arc<dyn tsm_sensors::Sensors> = Arc::from(tsm_sensors::create(HwSensors::Static));
    let monitor = Monitor::start(Arc::clone(&lcd), config, theme, sensors);
    std::thread::sleep(Duration::from_secs(2));

    let started = Instant::now();
    monitor.stop();
    assert!(started.elapsed() < Duration::from_secs(6));
    assert!(output.is_file());
    monitor.stop();
}
