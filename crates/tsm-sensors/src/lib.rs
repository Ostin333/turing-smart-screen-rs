// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(windows)]
pub mod lhm;
mod loadavg;
mod native;
mod platform;
mod stub;
#[cfg(windows)]
mod winapi;

pub use native::{NativeSensors, cpu_count, network_interfaces, uptime_seconds};
pub use stub::{RandomSensors, StaticSensors};
use tsm_core::HwSensors;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuStats {
    pub load_percent: f64,
    pub memory_percent: f64,
    pub memory_used_mb: f64,
    pub memory_total_mb: f64,
    pub temperature: f64,
}

impl Default for GpuStats {
    fn default() -> Self {
        Self {
            load_percent: f64::NAN,
            memory_percent: f64::NAN,
            memory_used_mb: f64::NAN,
            memory_total_mb: f64::NAN,
            temperature: f64::NAN,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NetStats {
    pub upload_rate: u64,
    pub uploaded: u64,
    pub download_rate: u64,
    pub downloaded: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiskIoStats {
    pub read_rate: u64,
    pub write_rate: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FanInfo {
    pub controller: String,
    pub label: String,
    pub percent: f64,
    pub rpm: f64,
}

pub trait Sensors: Send + Sync {
    fn cpu_percentage(&self, interval_seconds: f64) -> f64;
    fn cpu_frequency(&self) -> f64;
    fn cpu_load(&self) -> (f64, f64, f64);
    fn cpu_temperature(&self) -> f64;
    fn cpu_fan_percent(&self, fan_name: &str) -> f64;

    fn gpu_stats(&self) -> GpuStats;
    fn gpu_fps(&self) -> i64;
    fn gpu_fan_percent(&self) -> f64;
    fn gpu_frequency(&self) -> f64;
    fn gpu_is_available(&self) -> bool;

    fn memory_swap_percent(&self) -> f64;
    fn memory_virtual_percent(&self) -> f64;
    fn memory_virtual_used(&self) -> u64;
    fn memory_virtual_free(&self) -> u64;

    fn disk_usage_percent(&self) -> f64;
    fn disk_used(&self) -> u64;
    fn disk_free(&self) -> u64;
    fn disk_io(&self) -> DiskIoStats;

    fn net_stats(&self, interface: &str, interval_seconds: f64) -> NetStats;
}

pub fn create(kind: HwSensors) -> Box<dyn Sensors> {
    match kind {
        HwSensors::Stub => Box::new(RandomSensors),
        HwSensors::Static => Box::new(StaticSensors),
        HwSensors::Lhm => hardware_monitor_sensors(true),
        HwSensors::Auto => hardware_monitor_sensors(false),
        HwSensors::Python => Box::new(NativeSensors::new()),
    }
}

#[cfg(windows)]
fn hardware_monitor_sensors(requested: bool) -> Box<dyn Sensors> {
    if !is_elevated() {
        if requested {
            tracing::warn!(
                "LibreHardwareMonitor sensors need administrator rights, using native sensors without CPU temperature"
            );
        }
        return Box::new(NativeSensors::new());
    }
    match lhm::LhmSensors::start() {
        Ok(sensors) => Box::new(sensors),
        Err(error) => {
            tracing::warn!("{error:#}, using native sensors");
            Box::new(NativeSensors::new())
        }
    }
}

#[cfg(not(windows))]
fn hardware_monitor_sensors(requested: bool) -> Box<dyn Sensors> {
    if requested {
        tracing::warn!("LibreHardwareMonitor sensors are only available on Windows, using native sensors");
    }
    Box::new(NativeSensors::new())
}

#[cfg(windows)]
pub fn is_elevated() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

#[cfg(windows)]
pub fn is_cpu_driver_installed() -> bool {
    use windows::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY, RegCloseKey, RegOpenKeyExW,
    };
    [KEY_WOW64_64KEY, KEY_WOW64_32KEY].into_iter().any(|view| {
        let mut key = HKEY::default();
        let path = windows::core::w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PawnIO");
        let opened = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, path, None, KEY_READ | view, &mut key) }.is_ok();
        if opened {
            let _ = unsafe { RegCloseKey(key) };
        }
        opened
    })
}

#[cfg(not(windows))]
pub fn is_cpu_driver_installed() -> bool {
    true
}

pub fn missing_cpu_temperature_reason() -> &'static str {
    if !cfg!(windows) {
        "Your CPU temperature is not supported yet"
    } else if !is_cpu_driver_installed() {
        "No CPU temperature: the PawnIO driver is not installed (https://pawnio.eu)"
    } else if !is_elevated() {
        "No CPU temperature: the monitor runs without administrator rights"
    } else {
        "No CPU temperature from LibreHardwareMonitor yet"
    }
}

pub fn list_fans() -> Vec<FanInfo> {
    platform::fans()
}

pub fn is_cpu_fan(label: &str) -> bool {
    let label = label.to_lowercase();
    ["cpu", "proc"].iter().any(|word| label.contains(word))
}
