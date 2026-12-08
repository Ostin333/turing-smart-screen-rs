// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result};
use tsm_monitor::Monitor;

pub struct App {
    monitor: Monitor,
}

impl App {
    pub fn new(monitor: Monitor) -> Self {
        Self { monitor }
    }

    pub fn clean_stop(&self) {
        self.monitor.stop();
    }

    pub fn suspend(&self) {
        tracing::info!("Computer is going to sleep, display will turn off");
        self.monitor.suspend();
    }

    pub fn resume(&self) {
        tracing::info!("Computer is resuming from sleep, display will turn on");
        self.monitor.resume();
    }

    pub fn launch_configure(&self) -> Result<()> {
        let executable = configure_executable()?;
        Command::new(&executable)
            .spawn()
            .with_context(|| format!("Cannot start {}", executable.display()))?;
        Ok(())
    }
}

fn configure_executable() -> Result<PathBuf> {
    let current = std::env::current_exe().context("Cannot locate the running executable")?;
    let directory = current.parent().context("Executable has no parent directory")?;
    let path = directory.join(format!("configure{}", std::env::consts::EXE_SUFFIX));
    if path.is_file() {
        Ok(path)
    } else {
        anyhow::bail!("Configuration program not found: {}", path.display())
    }
}
