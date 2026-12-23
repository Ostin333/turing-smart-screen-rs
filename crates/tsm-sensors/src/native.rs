// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureSensor};
use sysinfo::{CpuRefreshKind, DiskRefreshKind, Disks, Gpus, MemoryRefreshKind, Networks, System};

use crate::loadavg::LoadAverage;
#[cfg(windows)]
use crate::winapi::CpuTimes;
use crate::{DiskIoStats, GpuStats, NetStats, Sensors, is_cpu_fan, platform};

const BYTES_PER_MIB: f64 = 1024.0 * 1024.0;

struct SendGpus(Gpus);

unsafe impl Send for SendGpus {}

enum GpuBackend {
    Nvidia(Box<Nvml>),
    Amd(SendGpus),
    Unsupported,
}

struct State {
    system: System,
    networks: Networks,
    disks: Disks,
    previous_counters: HashMap<String, (u64, u64)>,
    previous_disk_io: Option<DiskIoSample>,
    #[cfg(windows)]
    previous_cpu_times: Option<CpuTimes>,
    reported_missing_interfaces: std::collections::HashSet<String>,
    gpu: GpuBackend,
}

struct DiskIoSample {
    read: u64,
    written: u64,
    taken: Instant,
}

pub struct NativeSensors {
    state: Mutex<State>,
    load: LoadAverage,
    #[cfg(windows)]
    log_cpu_usage: std::sync::Once,
}

fn round_one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn percent_of(part: f64, total: f64) -> f64 {
    if total > 0.0 {
        round_one_decimal(part / total * 100.0)
    } else {
        0.0
    }
}

fn is_amd_vendor(vendor: &str) -> bool {
    let vendor = vendor.to_lowercase();
    ["amd", "advanced micro", "ati"]
        .iter()
        .any(|name| vendor.contains(name))
}

fn nvml_device_count(nvml: &Nvml) -> u32 {
    nvml.device_count().unwrap_or(0)
}

fn detect_gpu() -> GpuBackend {
    if let Ok(nvml) = Nvml::init()
        && nvml_device_count(&nvml) > 0
    {
        tracing::info!("Detected Nvidia GPU(s)");
        return GpuBackend::Nvidia(Box::new(nvml));
    }
    if let Ok(gpus) = Gpus::new_with_refreshed_list()
        && gpus
            .iter()
            .any(|gpu| gpu.vendor().is_some_and(is_amd_vendor))
    {
        tracing::info!("Detected AMD GPU(s)");
        return GpuBackend::Amd(SendGpus(gpus));
    }
    tracing::warn!("No supported GPU found");
    GpuBackend::Unsupported
}

fn system_root_mount() -> std::path::PathBuf {
    if cfg!(windows) {
        let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
        std::path::PathBuf::from(format!("{drive}\\"))
    } else {
        std::path::PathBuf::from("/")
    }
}

fn average(values: &[f64]) -> f64 {
    if values.is_empty() {
        f64::NAN
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

impl NativeSensors {
    pub fn new() -> Self {
        let mut system = System::new().expect("system information is supported on this platform");
        system.refresh_cpu_specifics(if cfg!(windows) {
            CpuRefreshKind::nothing().with_frequency()
        } else {
            CpuRefreshKind::everything()
        });
        let state = State {
            system,
            networks: Networks::new_with_refreshed_list()
                .expect("network information is supported on this platform"),
            disks: Disks::new().expect("disk information is supported on this platform"),
            previous_counters: HashMap::new(),
            previous_disk_io: None,
            #[cfg(windows)]
            previous_cpu_times: CpuTimes::now(),
            reported_missing_interfaces: std::collections::HashSet::new(),
            gpu: detect_gpu(),
        };
        Self {
            state: Mutex::new(state),
            load: LoadAverage::new(),
            #[cfg(windows)]
            log_cpu_usage: std::sync::Once::new(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn nvidia_stats(nvml: &Nvml) -> GpuStats {
        let mut loads = Vec::new();
        let mut used = Vec::new();
        let mut total = Vec::new();
        let mut temperatures = Vec::new();
        for index in 0..nvml_device_count(nvml) {
            let Ok(device) = nvml.device_by_index(index) else {
                continue;
            };
            if let Ok(rates) = device.utilization_rates() {
                loads.push(f64::from(rates.gpu));
            }
            if let Ok(memory) = device.memory_info() {
                used.push(memory.used as f64 / BYTES_PER_MIB);
                total.push(memory.total as f64 / BYTES_PER_MIB);
            }
            if let Ok(temperature) = device.temperature(TemperatureSensor::Gpu) {
                temperatures.push(f64::from(temperature));
            }
        }
        let memory_used_mb = average(&used);
        let memory_total_mb = average(&total);
        GpuStats {
            load_percent: average(&loads),
            memory_percent: memory_used_mb / memory_total_mb * 100.0,
            memory_used_mb,
            memory_total_mb,
            temperature: average(&temperatures),
        }
    }

    fn amd_stats(gpus: &mut Gpus) -> GpuStats {
        gpus.refresh(false);
        let Some(gpu) = gpus
            .iter()
            .find(|gpu| gpu.vendor().is_some_and(is_amd_vendor))
        else {
            return GpuStats::default();
        };
        let used = gpu.used_memory().map(|bytes| bytes as f64 / BYTES_PER_MIB);
        let total = gpu.total_memory().map(|bytes| bytes as f64 / BYTES_PER_MIB);
        let memory_percent = match (used, total) {
            (Some(used), Some(total)) if total > 0.0 => used / total * 100.0,
            _ => f64::NAN,
        };
        GpuStats {
            load_percent: gpu.usage().map_or(f64::NAN, f64::from),
            memory_percent,
            memory_used_mb: used.unwrap_or(f64::NAN),
            memory_total_mb: total.unwrap_or(f64::NAN),
            temperature: platform::amd_temperature(),
        }
    }
}

impl Default for NativeSensors {
    fn default() -> Self {
        Self::new()
    }
}

fn gpu_hwmon_fan_percent() -> f64 {
    platform::fans()
        .into_iter()
        .find(|fan| {
            let haystack = if fan.label.is_empty() {
                &fan.controller
            } else {
                &fan.label
            };
            haystack.to_lowercase().contains("gpu")
        })
        .map_or(f64::NAN, |fan| fan.percent)
}

impl Sensors for NativeSensors {
    #[cfg(windows)]
    fn cpu_percentage(&self, interval_seconds: f64) -> f64 {
        let started = CpuTimes::now();
        let earlier = if interval_seconds > 0.0 {
            std::thread::sleep(Duration::from_secs_f64(interval_seconds));
            started
        } else {
            self.lock().previous_cpu_times
        };
        let now = CpuTimes::now();
        self.lock().previous_cpu_times = now;
        let percent = match (now, earlier) {
            (Some(now), Some(earlier)) => now.busy_percent_since(earlier),
            _ => None,
        };
        self.log_cpu_usage.call_once(|| match percent {
            Some(percent) => tracing::info!("CPU usage: {percent:.1} %"),
            None => tracing::warn!("CPU usage is not available from Windows"),
        });
        round_one_decimal(percent.unwrap_or(0.0))
    }

    #[cfg(not(windows))]
    fn cpu_percentage(&self, interval_seconds: f64) -> f64 {
        {
            let mut state = self.lock();
            state.system.refresh_cpu_usage();
        }
        if interval_seconds > 0.0 {
            std::thread::sleep(Duration::from_secs_f64(interval_seconds));
            self.lock().system.refresh_cpu_usage();
        }
        round_one_decimal(f64::from(self.lock().system.global_cpu_usage()))
    }

    fn cpu_frequency(&self) -> f64 {
        let mut state = self.lock();
        state.system.refresh_cpu_frequency();
        let frequencies: Vec<f64> = state
            .system
            .cpus()
            .iter()
            .map(|cpu| cpu.frequency() as f64)
            .filter(|frequency| *frequency > 0.0)
            .collect();
        average(&frequencies)
    }

    fn cpu_load(&self) -> (f64, f64, f64) {
        self.load.get()
    }

    fn cpu_temperature(&self) -> f64 {
        platform::cpu_temperature()
    }

    fn cpu_fan_percent(&self, fan_name: &str) -> f64 {
        let fans = platform::fans();
        for fan in &fans {
            let full_name = format!("{}/{}", fan.controller, fan.label);
            if !fan_name.is_empty() && fan_name == full_name {
                return fan.percent;
            }
            if is_cpu_fan(&fan.label) || is_cpu_fan(&fan.controller) {
                return fan.percent;
            }
        }
        f64::NAN
    }

    fn gpu_stats(&self) -> GpuStats {
        let mut state = self.lock();
        match &mut state.gpu {
            GpuBackend::Nvidia(nvml) => {
                let stats = Self::nvidia_stats(nvml);
                if !stats.load_percent.is_nan() {
                    return stats;
                }
                let Ok(reconnected) = Nvml::init() else {
                    return stats;
                };
                **nvml = reconnected;
                let stats = Self::nvidia_stats(nvml);
                if !stats.load_percent.is_nan() {
                    tracing::info!("Reconnected to the Nvidia driver");
                }
                stats
            }
            GpuBackend::Amd(gpus) => Self::amd_stats(&mut gpus.0),
            GpuBackend::Unsupported => GpuStats::default(),
        }
    }

    fn gpu_fps(&self) -> i64 {
        -1
    }

    fn gpu_fan_percent(&self) -> f64 {
        let state = self.lock();
        match &state.gpu {
            GpuBackend::Nvidia(nvml) => {
                let speeds: Vec<f64> = (0..nvml_device_count(nvml))
                    .filter_map(|index| nvml.device_by_index(index).ok()?.fan_speed(0).ok())
                    .map(f64::from)
                    .collect();
                if speeds.is_empty() {
                    gpu_hwmon_fan_percent()
                } else {
                    average(&speeds)
                }
            }
            GpuBackend::Amd(_) => {
                let from_hwmon = gpu_hwmon_fan_percent();
                if from_hwmon.is_nan() {
                    platform::amd_fan_percent()
                } else {
                    from_hwmon
                }
            }
            GpuBackend::Unsupported => f64::NAN,
        }
    }

    fn gpu_frequency(&self) -> f64 {
        let state = self.lock();
        match &state.gpu {
            GpuBackend::Nvidia(nvml) => nvml
                .device_by_index(0)
                .and_then(|device| device.clock_info(Clock::Graphics))
                .map_or(f64::NAN, f64::from),
            GpuBackend::Amd(_) => platform::amd_frequency(),
            GpuBackend::Unsupported => f64::NAN,
        }
    }

    fn gpu_is_available(&self) -> bool {
        !matches!(self.lock().gpu, GpuBackend::Unsupported)
    }

    fn memory_swap_percent(&self) -> f64 {
        #[cfg(windows)]
        if let Some(percent) = crate::winapi::swap_usage_percent() {
            return round_one_decimal(percent);
        }
        let mut state = self.lock();
        state
            .system
            .refresh_memory_specifics(MemoryRefreshKind::everything());
        percent_of(
            state.system.used_swap() as f64,
            state.system.total_swap() as f64,
        )
    }

    fn memory_virtual_percent(&self) -> f64 {
        let mut state = self.lock();
        state
            .system
            .refresh_memory_specifics(MemoryRefreshKind::everything());
        let total = state.system.total_memory() as f64;
        percent_of(total - state.system.available_memory() as f64, total)
    }

    fn memory_virtual_used(&self) -> u64 {
        let mut state = self.lock();
        state
            .system
            .refresh_memory_specifics(MemoryRefreshKind::everything());
        state
            .system
            .total_memory()
            .saturating_sub(state.system.available_memory())
    }

    fn memory_virtual_free(&self) -> u64 {
        let mut state = self.lock();
        state
            .system
            .refresh_memory_specifics(MemoryRefreshKind::everything());
        state.system.available_memory()
    }

    fn disk_usage_percent(&self) -> f64 {
        match self.disk_space() {
            Some((total, free)) => percent_of((total - free) as f64, total as f64),
            None => f64::NAN,
        }
    }

    fn disk_used(&self) -> u64 {
        self.disk_space()
            .map_or(0, |(total, free)| total.saturating_sub(free))
    }

    fn disk_free(&self) -> u64 {
        self.disk_space().map_or(0, |(_, free)| free)
    }

    fn disk_io(&self) -> DiskIoStats {
        let mut state = self.lock();
        state
            .disks
            .refresh_specifics(true, DiskRefreshKind::nothing().with_io_usage());
        let (read, written) = state.disks.iter().fold((0u64, 0u64), |(read, written), disk| {
            let usage = disk.usage();
            (read + usage.total_read_bytes, written + usage.total_written_bytes)
        });
        let sample = DiskIoSample { read, written, taken: Instant::now() };
        let previous = state.previous_disk_io.replace(sample);
        let Some(previous) = previous else {
            return DiskIoStats::default();
        };
        let seconds = previous.taken.elapsed().as_secs_f64();
        if seconds <= 0.0 {
            return DiskIoStats::default();
        }
        DiskIoStats {
            read_rate: (read.saturating_sub(previous.read) as f64 / seconds) as u64,
            write_rate: (written.saturating_sub(previous.written) as f64 / seconds) as u64,
        }
    }

    fn net_stats(&self, interface: &str, interval_seconds: f64) -> NetStats {
        if interface.is_empty() {
            return NetStats::default();
        }
        let mut state = self.lock();
        state.networks.refresh(true);
        let Some(data) = state.networks.get(std::ffi::OsStr::new(interface)) else {
            if !state.reported_missing_interfaces.insert(interface.to_owned()) {
                return NetStats::default();
            }
            tracing::warn!(
                "Network interface '{interface}' not found or disconnected, showing no traffic. Check names in config.yaml."
            );
            return NetStats::default();
        };
        let sent = data.total_transmitted();
        let received = data.total_received();
        let previous = state
            .previous_counters
            .insert(interface.to_owned(), (sent, received));
        match previous {
            Some((previous_sent, previous_received)) if interval_seconds > 0.0 => NetStats {
                upload_rate: (sent.saturating_sub(previous_sent) as f64 / interval_seconds) as u64,
                uploaded: sent,
                download_rate: (received.saturating_sub(previous_received) as f64
                    / interval_seconds) as u64,
                downloaded: received,
            },
            _ => NetStats::default(),
        }
    }
}

impl NativeSensors {
    fn disk_space(&self) -> Option<(u64, u64)> {
        let mut state = self.lock();
        state
            .disks
            .refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
        let root = system_root_mount();
        state
            .disks
            .iter()
            .find(|disk| disk.mount_point() == root)
            .map(|disk| (disk.total_space(), disk.available_space()))
    }
}

pub fn cpu_count() -> usize {
    System::new().map_or(0, |mut system| {
        system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_frequency());
        system.cpus().len()
    })
}

pub fn network_interfaces() -> Vec<String> {
    #[cfg(windows)]
    {
        let names = crate::winapi::adapter_names();
        if !names.is_empty() {
            return names;
        }
    }
    let mut names: Vec<String> = Networks::new_with_refreshed_list()
        .map(|networks| {
            networks
                .keys()
                .map(|name| name.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

pub fn uptime_seconds() -> u64 {
    System::uptime().unwrap_or(0)
}
