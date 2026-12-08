// SPDX-License-Identifier: GPL-3.0-or-later

mod cpu;
mod custom;
mod date;
mod disk;
mod gpu;
mod memory;
mod net;
mod ping;
mod uptime;
mod weather;

use std::sync::Arc;

use serde_yaml_ng::Value;
use tsm_core::theme::ValueExt;
use tsm_core::{AppConfig, HwSensors};
use tsm_sensors::Sensors;

use crate::screen::Screen;

pub struct StatsContext {
    pub screen: Screen,
    pub sensors: Arc<dyn Sensors>,
    pub config: Arc<AppConfig>,
}

impl StatsContext {
    pub fn hw_sensors(&self) -> HwSensors {
        self.config.config.hw_sensors
    }

    pub fn uses_fake_sensors(&self) -> bool {
        matches!(self.hw_sensors(), HwSensors::Static | HwSensors::Stub)
    }
}

pub trait StatJob: Send {
    fn name(&self) -> &'static str;

    fn interval_seconds(&self) -> f64;

    fn run(&mut self, context: &StatsContext);
}

pub fn build_jobs(stats: &Value, include_gpu: bool) -> Vec<Box<dyn StatJob>> {
    let mut jobs: Vec<Box<dyn StatJob>> = vec![
        Box::new(cpu::CpuPercentage::new(stats)),
        Box::new(cpu::CpuFrequency::new(stats)),
        Box::new(cpu::CpuLoad::new(stats)),
        Box::new(cpu::CpuTemperature::new(stats)),
        Box::new(cpu::CpuFanSpeed::new(stats)),
    ];
    if include_gpu {
        jobs.push(Box::new(gpu::GpuStats::new(stats)));
    }
    jobs.push(Box::new(memory::MemoryStats::new(stats)));
    jobs.push(Box::new(disk::DiskStats::new(stats)));
    jobs.push(Box::new(net::NetStats::new(stats)));
    jobs.push(Box::new(date::DateStats::new(stats)));
    jobs.push(Box::new(uptime::UptimeStats::new(stats)));
    jobs.push(Box::new(custom::CustomStats::new(stats)));
    jobs.push(Box::new(weather::WeatherStats::new(stats)));
    jobs.push(Box::new(ping::PingStats::new(stats)));
    jobs
}

fn interval_of(node: &Value) -> f64 {
    node["INTERVAL"].f64_or(0.0).max(0.0)
}

fn disable_if_shown(metric: &mut Value, parts: &[&str], warning: &str) {
    if parts.iter().any(|part| metric[*part]["SHOW"].bool_or(false)) {
        tracing::warn!("{warning}");
        for part in parts {
            metric[*part]["SHOW"] = Value::Bool(false);
        }
    }
}
