// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

use anyhow::Result;
use tsm_core::Theme;
use tsm_lcd::Lcd;

#[derive(Default)]
pub struct Lifecycle {
    stopping: AtomicBool,
    suspended: AtomicBool,
    refresh_generation: AtomicU64,
    gate: Mutex<()>,
    wake: Condvar,
}

impl Lifecycle {
    pub fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended.load(Ordering::SeqCst)
    }

    pub fn set_suspended(&self, suspended: bool) {
        self.suspended.store(suspended, Ordering::SeqCst);
    }

    pub fn request_stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        let _gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        self.wake.notify_all();
    }

    pub fn refresh_generation(&self) -> u64 {
        self.refresh_generation.load(Ordering::SeqCst)
    }

    pub fn request_refresh(&self) {
        self.refresh_generation.fetch_add(1, Ordering::SeqCst);
        let _gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        self.wake.notify_all();
    }

    pub fn sleep_until(&self, deadline: Instant) -> bool {
        self.sleep_until_or_refresh(deadline, self.refresh_generation())
    }

    pub fn sleep_until_or_refresh(&self, deadline: Instant, seen_generation: u64) -> bool {
        let mut gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        while !self.is_stopping() && self.refresh_generation() == seen_generation {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            gate = self
                .wake
                .wait_timeout(gate, deadline - now)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        !self.is_stopping()
    }
}

#[derive(Clone)]
pub struct Screen {
    lcd: Arc<Mutex<Lcd>>,
    theme: Arc<Theme>,
    lifecycle: Arc<Lifecycle>,
}

impl Screen {
    pub fn new(lcd: Arc<Mutex<Lcd>>, theme: Arc<Theme>) -> Self {
        Self { lcd, theme, lifecycle: Arc::new(Lifecycle::default()) }
    }

    pub fn lcd(&self) -> &Arc<Mutex<Lcd>> {
        &self.lcd
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn lifecycle(&self) -> &Arc<Lifecycle> {
        &self.lifecycle
    }

    pub fn lock(&self) -> MutexGuard<'_, Lcd> {
        self.lcd.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn draw(&self, action: impl FnOnce(&mut Lcd) -> Result<()>) {
        let mut lcd = self.lock();
        if self.lifecycle.is_stopping() || self.lifecycle.is_suspended() {
            return;
        }
        if let Err(error) = action(&mut lcd) {
            tracing::error!("Display error: {error:#}");
        }
    }
}
