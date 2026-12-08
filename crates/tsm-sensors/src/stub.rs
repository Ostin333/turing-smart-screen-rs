// SPDX-License-Identifier: GPL-3.0-or-later

use rand::RngExt;

use crate::{DiskIoStats, GpuStats, NetStats, Sensors};

pub struct RandomSensors;

fn percent() -> f64 {
    rand::rng().random_range(0.0..100.0)
}

fn temperature() -> f64 {
    rand::rng().random_range(30.0..90.0)
}

fn frequency() -> f64 {
    rand::rng().random_range(800.0..3400.0)
}

fn network_bytes() -> u64 {
    rand::rng().random_range(1_000_000..=999_000_000)
}

impl Sensors for RandomSensors {
    fn cpu_percentage(&self, _interval_seconds: f64) -> f64 {
        percent()
    }

    fn cpu_frequency(&self) -> f64 {
        frequency()
    }

    fn cpu_load(&self) -> (f64, f64, f64) {
        (percent(), percent(), percent())
    }

    fn cpu_temperature(&self) -> f64 {
        temperature()
    }

    fn cpu_fan_percent(&self, _fan_name: &str) -> f64 {
        percent()
    }

    fn gpu_stats(&self) -> GpuStats {
        GpuStats {
            load_percent: percent(),
            memory_percent: percent(),
            memory_used_mb: rand::rng().random_range(300.0..16000.0),
            memory_total_mb: 16000.0,
            temperature: temperature(),
        }
    }

    fn gpu_fps(&self) -> i64 {
        rand::rng().random_range(20..=120)
    }

    fn gpu_fan_percent(&self) -> f64 {
        percent()
    }

    fn gpu_frequency(&self) -> f64 {
        frequency()
    }

    fn gpu_is_available(&self) -> bool {
        true
    }

    fn memory_swap_percent(&self) -> f64 {
        percent()
    }

    fn memory_virtual_percent(&self) -> f64 {
        percent()
    }

    fn memory_virtual_used(&self) -> u64 {
        rand::rng().random_range(300_000_000..=16_000_000_000)
    }

    fn memory_virtual_free(&self) -> u64 {
        rand::rng().random_range(300_000_000..=16_000_000_000)
    }

    fn disk_usage_percent(&self) -> f64 {
        percent()
    }

    fn disk_used(&self) -> u64 {
        rand::rng().random_range(1_000_000_000..=2_000_000_000_000)
    }

    fn disk_free(&self) -> u64 {
        rand::rng().random_range(1_000_000_000..=2_000_000_000_000)
    }

    fn disk_io(&self) -> DiskIoStats {
        DiskIoStats { read_rate: network_bytes(), write_rate: network_bytes() }
    }

    fn net_stats(&self, _interface: &str, _interval_seconds: f64) -> NetStats {
        NetStats {
            upload_rate: network_bytes(),
            uploaded: network_bytes(),
            download_rate: network_bytes(),
            downloaded: network_bytes(),
        }
    }
}

pub struct StaticSensors;

const PERCENT: f64 = 50.0;
const TEMPERATURE: f64 = 67.3;
const CPU_FREQ_MHZ: f64 = 2400.0;
const DISK_TOTAL_GB: f64 = 1000.0;
const MEMORY_TOTAL_GB: f64 = 64.0;
const GPU_MEM_TOTAL_GB: f64 = 32.0;
const NETWORK_SPEED_BYTES: u64 = 1_061_000_000;
const GPU_FPS: i64 = 120;
const GPU_FREQ_MHZ: f64 = 1500.0;
const GIGABYTE: u64 = 1_000_000_000;

fn used_gigabytes(total_gb: f64) -> u64 {
    (total_gb / 100.0 * PERCENT) as u64 * GIGABYTE
}

fn free_gigabytes(total_gb: f64) -> u64 {
    (total_gb / 100.0 * (100.0 - PERCENT)) as u64 * GIGABYTE
}

impl Sensors for StaticSensors {
    fn cpu_percentage(&self, _interval_seconds: f64) -> f64 {
        PERCENT
    }

    fn cpu_frequency(&self) -> f64 {
        CPU_FREQ_MHZ
    }

    fn cpu_load(&self) -> (f64, f64, f64) {
        (PERCENT, PERCENT, PERCENT)
    }

    fn cpu_temperature(&self) -> f64 {
        TEMPERATURE
    }

    fn cpu_fan_percent(&self, _fan_name: &str) -> f64 {
        PERCENT
    }

    fn gpu_stats(&self) -> GpuStats {
        GpuStats {
            load_percent: PERCENT,
            memory_percent: PERCENT,
            memory_used_mb: GPU_MEM_TOTAL_GB / 100.0 * PERCENT * 1024.0,
            memory_total_mb: GPU_MEM_TOTAL_GB * 1024.0,
            temperature: TEMPERATURE,
        }
    }

    fn gpu_fps(&self) -> i64 {
        GPU_FPS
    }

    fn gpu_fan_percent(&self) -> f64 {
        PERCENT
    }

    fn gpu_frequency(&self) -> f64 {
        GPU_FREQ_MHZ
    }

    fn gpu_is_available(&self) -> bool {
        true
    }

    fn memory_swap_percent(&self) -> f64 {
        PERCENT
    }

    fn memory_virtual_percent(&self) -> f64 {
        PERCENT
    }

    fn memory_virtual_used(&self) -> u64 {
        used_gigabytes(MEMORY_TOTAL_GB)
    }

    fn memory_virtual_free(&self) -> u64 {
        free_gigabytes(MEMORY_TOTAL_GB)
    }

    fn disk_usage_percent(&self) -> f64 {
        PERCENT
    }

    fn disk_used(&self) -> u64 {
        used_gigabytes(DISK_TOTAL_GB)
    }

    fn disk_free(&self) -> u64 {
        free_gigabytes(DISK_TOTAL_GB)
    }

    fn disk_io(&self) -> DiskIoStats {
        DiskIoStats { read_rate: NETWORK_SPEED_BYTES, write_rate: NETWORK_SPEED_BYTES }
    }

    fn net_stats(&self, _interface: &str, _interval_seconds: f64) -> NetStats {
        NetStats {
            upload_rate: NETWORK_SPEED_BYTES,
            uploaded: NETWORK_SPEED_BYTES,
            download_rate: NETWORK_SPEED_BYTES,
            downloaded: NETWORK_SPEED_BYTES,
        }
    }
}
