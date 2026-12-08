// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use tsm_core::launch::Mode;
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

    pub fn launch(&self, mode: Mode) -> Result<()> {
        tsm_core::launch::spawn(mode)
    }
}
