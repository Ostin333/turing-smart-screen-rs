// SPDX-License-Identifier: GPL-3.0-or-later

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use tsm_core::{AppConfig, Theme};
use tsm_lcd::Lcd;
use tsm_sensors::Sensors;

use crate::display;
use crate::screen::{Lifecycle, Screen};
use crate::stats::{StatJob, StatsContext, build_jobs};

pub const DELAY_BETWEEN_THREADS: Duration = Duration::from_millis(250);
const STOP_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Monitor {
    context: Arc<StatsContext>,
    theme: Arc<Theme>,
    launcher: Mutex<Option<JoinHandle<()>>>,
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
    stopped: Mutex<bool>,
}

fn new_context(
    lcd: Arc<Mutex<Lcd>>,
    config: Arc<AppConfig>,
    theme: &Arc<Theme>,
    sensors: Arc<dyn Sensors>,
) -> StatsContext {
    StatsContext { screen: Screen::new(lcd, Arc::clone(theme)), sensors, config }
}

fn run_job_once(job: &mut dyn StatJob, context: &StatsContext) {
    let outcome = catch_unwind(AssertUnwindSafe(|| job.run(context)));
    if outcome.is_err() {
        tracing::error!("Stats job {} failed", job.name());
    }
}

fn worker_loop(mut job: Box<dyn StatJob>, context: Arc<StatsContext>, interval: Duration) {
    let lifecycle = Arc::clone(context.screen.lifecycle());
    while !lifecycle.is_stopping() {
        let next_run = Instant::now() + interval;
        let seen_generation = lifecycle.refresh_generation();
        run_job_once(job.as_mut(), &context);
        if !lifecycle.sleep_until_or_refresh(next_run, seen_generation) {
            break;
        }
    }
}

fn launch_workers(
    jobs: Vec<Box<dyn StatJob>>,
    context: &Arc<StatsContext>,
    workers: &Mutex<Vec<JoinHandle<()>>>,
) {
    let lifecycle: Arc<Lifecycle> = Arc::clone(context.screen.lifecycle());
    for job in jobs {
        if lifecycle.is_stopping() {
            return;
        }
        let seconds = job.interval_seconds();
        if seconds <= 0.0 {
            continue;
        }
        let name = job.name();
        let worker_context = Arc::clone(context);
        let spawned = thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || worker_loop(job, worker_context, Duration::from_secs_f64(seconds)));
        match spawned {
            Ok(handle) => workers.lock().unwrap_or_else(|e| e.into_inner()).push(handle),
            Err(error) => tracing::error!("Cannot start stats job {name}: {error}"),
        }
        let deadline = Instant::now() + DELAY_BETWEEN_THREADS;
        if !lifecycle.sleep_until(deadline) {
            return;
        }
    }
}

impl Monitor {
    pub fn start(
        lcd: Arc<Mutex<Lcd>>,
        config: Arc<AppConfig>,
        theme: Arc<Theme>,
        sensors: Arc<dyn Sensors>,
    ) -> Monitor {
        tracing::info!("Starting system monitoring");
        let context = Arc::new(new_context(lcd, config, &theme, sensors));
        let include_gpu = context.sensors.gpu_is_available();
        let jobs = build_jobs(theme.stats(), include_gpu);
        let workers = Arc::new(Mutex::new(Vec::new()));
        let launcher = {
            let context = Arc::clone(&context);
            let workers = Arc::clone(&workers);
            thread::Builder::new()
                .name("Monitor_Launcher".to_owned())
                .spawn(move || launch_workers(jobs, &context, &workers))
                .map_err(|error| tracing::error!("Cannot start monitoring: {error}"))
                .ok()
        };
        Monitor { context, theme, launcher: Mutex::new(launcher), workers, stopped: Mutex::new(false) }
    }

    pub fn run_iterations(
        lcd: Arc<Mutex<Lcd>>,
        config: Arc<AppConfig>,
        theme: Arc<Theme>,
        sensors: Arc<dyn Sensors>,
        iterations: u32,
    ) {
        let context = new_context(lcd, config, &theme, sensors);
        let mut jobs = build_jobs(theme.stats(), true);
        for iteration in 0..iterations {
            tracing::debug!("Iteration #{iteration}");
            for job in &mut jobs {
                run_job_once(job.as_mut(), &context);
            }
        }
    }

    pub fn run_enabled_jobs_once(
        lcd: Arc<Mutex<Lcd>>,
        config: Arc<AppConfig>,
        theme: Arc<Theme>,
        sensors: Arc<dyn Sensors>,
    ) {
        let context = new_context(lcd, config, &theme, sensors);
        let mut jobs = build_jobs(theme.stats(), true);
        for job in jobs.iter_mut().filter(|job| job.interval_seconds() > 0.0) {
            run_job_once(job.as_mut(), &context);
        }
    }

    pub fn screen(&self) -> &Screen {
        &self.context.screen
    }

    pub fn suspend(&self) {
        let screen = &self.context.screen;
        let mut lcd = screen.lock();
        screen.lifecycle().set_suspended(true);
        if let Err(error) = display::turn_off(&mut lcd) {
            tracing::error!("Cannot turn display off: {error:#}");
        }
    }

    pub fn resume(&self) {
        let screen = &self.context.screen;
        let mut lcd = screen.lock();
        if screen.lifecycle().is_stopping() {
            return;
        }
        let config = &self.context.config;
        let theme = &self.theme;
        let outcome = display::turn_on(&mut lcd, config, theme)
            .and_then(|()| display::display_static_images(&mut lcd, theme))
            .and_then(|()| display::display_static_text(&mut lcd, theme));
        if let Err(error) = outcome {
            tracing::error!("Cannot restore display after resume: {error:#}");
        }
        screen.forget_drawn_elements();
        screen.lifecycle().set_suspended(false);
        screen.lifecycle().request_refresh();
    }

    pub fn stop(&self) {
        {
            let mut stopped = self.stopped.lock().unwrap_or_else(|e| e.into_inner());
            if *stopped {
                return;
            }
            *stopped = true;
        }
        let screen = &self.context.screen;
        screen.lifecycle().request_stop();
        {
            let mut lcd = screen.lock();
            if let Err(error) = display::turn_off(&mut lcd) {
                tracing::error!("Cannot turn display off: {error:#}");
            }
        }
        if let Some(launcher) = self.launcher.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = launcher.join();
        }
        self.wait_for_workers();
    }

    fn wait_for_workers(&self) {
        let started = Instant::now();
        tracing::info!("Waiting for pending display updates ({}s max)...", STOP_TIMEOUT.as_secs());
        let mut workers = std::mem::take(&mut *self.workers.lock().unwrap_or_else(|e| e.into_inner()));
        while started.elapsed() < STOP_TIMEOUT && workers.iter().any(|worker| !worker.is_finished()) {
            thread::sleep(Duration::from_millis(50));
        }
        for worker in workers.drain(..) {
            if worker.is_finished() {
                let _ = worker.join();
            }
        }
        tracing::debug!("(Waited {:.1}s)", started.elapsed().as_secs_f64());
    }
}
