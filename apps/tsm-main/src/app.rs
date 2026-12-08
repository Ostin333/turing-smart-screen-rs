// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::process::Command;

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result};
use tsm_monitor::Monitor;

pub struct App {
    monitor: Monitor,
    off_when_locked: bool,
    locked: AtomicBool,
}

impl App {
    pub fn new(monitor: Monitor, off_when_locked: bool) -> Self {
        Self { monitor, off_when_locked, locked: AtomicBool::new(false) }
    }

    pub fn session_locked(&self) {
        self.locked.store(true, Ordering::SeqCst);
        if self.off_when_locked {
            tracing::info!("Computer is locked, display will turn off");
            self.monitor.suspend();
        }
    }

    pub fn session_unlocked(&self) {
        let was_locked = self.locked.swap(false, Ordering::SeqCst);
        if self.off_when_locked && was_locked {
            tracing::info!("Computer is unlocked, display will turn on");
            self.monitor.resume();
        }
    }

    pub fn clean_stop(&self) {
        self.monitor.stop();
    }

    pub fn suspend(&self) {
        tracing::info!("Computer is going to sleep, display will turn off");
        self.monitor.suspend();
    }

    pub fn resume(&self) {
        if self.off_when_locked && self.locked.load(Ordering::SeqCst) {
            tracing::info!("Computer is resuming from sleep, display stays off until it is unlocked");
            return;
        }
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
