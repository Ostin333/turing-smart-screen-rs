// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};

use crate::native::NativeSensors;
use crate::{GpuStats, NetStats, Sensors};

const HELPER_SCRIPT: &str = include_str!("lhm_helper.ps1");
const LIBRARY_FILE: &str = "LibreHardwareMonitorLib.dll";
const UPDATE_INTERVAL_MS: u32 = 1000;
const CPU_FAN_MARKER: &str = "#2";

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub hardware_type: String,
    pub hardware_name: String,
    pub sensor_type: String,
    pub sensor_name: String,
    pub value: f64,
}

pub fn parse_reading(line: &str) -> Option<Reading> {
    let mut fields = line.splitn(5, '|');
    let hardware_type = fields.next()?.to_owned();
    let hardware_name = fields.next()?.to_owned();
    let sensor_type = fields.next()?.to_owned();
    let sensor_name = fields.next()?.to_owned();
    let value = fields.next()?.trim().parse().ok()?;
    Some(Reading { hardware_type, hardware_name, sensor_type, sensor_name, value })
}

pub fn cpu_temperature(readings: &[Reading]) -> f64 {
    let temperatures: Vec<&Reading> = readings
        .iter()
        .filter(|reading| reading.hardware_type == "Cpu" && reading.sensor_type == "Temperature")
        .filter(|reading| reading.value > 0.0)
        .collect();
    ["Core Average", "Core Max", "CPU Package", "Core"]
        .iter()
        .find_map(|prefix| temperatures.iter().find(|reading| reading.sensor_name.starts_with(prefix)))
        .map_or(f64::NAN, |reading| reading.value)
}

pub fn cpu_fan_percent(readings: &[Reading], fan_name: &str) -> f64 {
    let controls = readings.iter().filter(|reading| reading.sensor_type == "Control");
    let mut chosen = controls.clone().filter(|reading| {
        if fan_name.is_empty() {
            reading.sensor_name.contains(CPU_FAN_MARKER)
        } else {
            fan_name == reading.sensor_name || fan_name == format!("{}/{}", reading.hardware_name, reading.sensor_name)
        }
    });
    chosen.next().map_or(f64::NAN, |reading| reading.value)
}

pub fn helper_directory() -> PathBuf {
    tsm_core::paths::program_dir().join("external").join("LibreHardwareMonitor")
}

pub struct LhmSensors {
    native: NativeSensors,
    readings: Arc<Mutex<Vec<Reading>>>,
    helper: Mutex<Child>,
    _helper_lifetime: Option<KillOnCloseJob>,
    reported_temperature: AtomicBool,
}

impl LhmSensors {
    pub fn start() -> Result<Self> {
        let directory = helper_directory();
        if !directory.join(LIBRARY_FILE).is_file() {
            bail!("{LIBRARY_FILE} not found in {}", directory.display());
        }
        let mut child = helper_command(&directory)
            .spawn()
            .context("Cannot start the LibreHardwareMonitor helper")?;
        let helper_lifetime = KillOnCloseJob::assign(&child)
            .map_err(|error| tracing::warn!("Cannot tie the LibreHardwareMonitor helper to this process: {error:#}"))
            .ok();
        let stdout = child.stdout.take().context("LibreHardwareMonitor helper has no output")?;
        let readings = Arc::new(Mutex::new(Vec::new()));
        let shared = Arc::clone(&readings);
        std::thread::Builder::new()
            .name("LHM_Reader".to_owned())
            .spawn(move || read_helper_output(stdout, &shared))
            .context("Cannot start the LibreHardwareMonitor reader")?;
        tracing::info!("Using LibreHardwareMonitor sensors from {}", directory.display());
        Ok(Self {
            native: NativeSensors::new(),
            readings,
            helper: Mutex::new(child),
            _helper_lifetime: helper_lifetime,
            reported_temperature: AtomicBool::new(false),
        })
    }

    fn snapshot(&self) -> Vec<Reading> {
        self.readings.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for LhmSensors {
    fn drop(&mut self) {
        let mut helper = self.helper.lock().unwrap_or_else(|e| e.into_inner());
        let _ = helper.kill();
        let _ = helper.wait();
    }
}

struct KillOnCloseJob(isize);

impl KillOnCloseJob {
    fn assign(child: &Child) -> Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
        };
        let job = unsafe { CreateJobObjectW(None, windows::core::PCWSTR::null()) }.context("Cannot create a job object")?;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let configured = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        }
        .and_then(|()| unsafe { AssignProcessToJobObject(job, HANDLE(child.as_raw_handle())) });
        if let Err(error) = configured {
            let _ = unsafe { CloseHandle(job) };
            return Err(error).context("Cannot configure the job object");
        }
        Ok(Self(job.0 as isize))
    }
}

impl Drop for KillOnCloseJob {
    fn drop(&mut self) {
        let handle = windows::Win32::Foundation::HANDLE(self.0 as *mut std::ffi::c_void);
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(handle) };
    }
}

fn helper_command(directory: &std::path::Path) -> Command {
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand"])
        .arg(encode_command(HELPER_SCRIPT))
        .env("TSM_LHM_DIR", directory)
        .env("TSM_LHM_INTERVAL_MS", UPDATE_INTERVAL_MS.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn read_helper_output(stdout: ChildStdout, readings: &Mutex<Vec<Reading>>) {
    let mut batch = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match line.trim_end() {
            "BEGIN" => batch.clear(),
            "END" => *readings.lock().unwrap_or_else(|e| e.into_inner()) = std::mem::take(&mut batch),
            other => batch.extend(parse_reading(other)),
        }
    }
    tracing::warn!("LibreHardwareMonitor helper stopped, hardware sensor values are no longer updated");
    readings.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

fn encode_command(script: &str) -> String {
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64_encode(&bytes)
}

fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let triple = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for position in 0..4 {
            if position <= chunk.len() {
                encoded.push(ALPHABET[((triple >> (18 - 6 * position)) & 0x3f) as usize] as char);
            } else {
                encoded.push('=');
            }
        }
    }
    encoded
}

impl Sensors for LhmSensors {
    fn cpu_percentage(&self, interval_seconds: f64) -> f64 {
        self.native.cpu_percentage(interval_seconds)
    }

    fn cpu_frequency(&self) -> f64 {
        self.native.cpu_frequency()
    }

    fn cpu_load(&self) -> (f64, f64, f64) {
        self.native.cpu_load()
    }

    fn cpu_temperature(&self) -> f64 {
        let temperature = cpu_temperature(&self.snapshot());
        if temperature.is_nan() {
            return self.native.cpu_temperature();
        }
        if !self.reported_temperature.swap(true, Ordering::Relaxed) {
            tracing::info!("CPU temperature from LibreHardwareMonitor: {temperature:.1} °C");
        }
        temperature
    }

    fn cpu_fan_percent(&self, fan_name: &str) -> f64 {
        let percent = cpu_fan_percent(&self.snapshot(), fan_name);
        if percent.is_nan() { self.native.cpu_fan_percent(fan_name) } else { percent }
    }

    fn gpu_stats(&self) -> GpuStats {
        self.native.gpu_stats()
    }

    fn gpu_fps(&self) -> i64 {
        self.native.gpu_fps()
    }

    fn gpu_fan_percent(&self) -> f64 {
        self.native.gpu_fan_percent()
    }

    fn gpu_frequency(&self) -> f64 {
        self.native.gpu_frequency()
    }

    fn gpu_is_available(&self) -> bool {
        self.native.gpu_is_available()
    }

    fn memory_swap_percent(&self) -> f64 {
        self.native.memory_swap_percent()
    }

    fn memory_virtual_percent(&self) -> f64 {
        self.native.memory_virtual_percent()
    }

    fn memory_virtual_used(&self) -> u64 {
        self.native.memory_virtual_used()
    }

    fn memory_virtual_free(&self) -> u64 {
        self.native.memory_virtual_free()
    }

    fn disk_usage_percent(&self) -> f64 {
        self.native.disk_usage_percent()
    }

    fn disk_used(&self) -> u64 {
        self.native.disk_used()
    }

    fn disk_free(&self) -> u64 {
        self.native.disk_free()
    }

    fn net_stats(&self, interface: &str, interval_seconds: f64) -> NetStats {
        self.native.net_stats(interface, interval_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(hardware_type: &str, sensor_type: &str, sensor_name: &str, value: f64) -> Reading {
        Reading {
            hardware_type: hardware_type.to_owned(),
            hardware_name: "Board".to_owned(),
            sensor_type: sensor_type.to_owned(),
            sensor_name: sensor_name.to_owned(),
            value,
        }
    }

    #[test]
    fn parses_helper_lines() {
        let parsed = parse_reading("Cpu|AMD Ryzen 5 7500F|Temperature|Core (Tctl/Tdie)|48.5").unwrap();
        assert_eq!(parsed.hardware_name, "AMD Ryzen 5 7500F");
        assert_eq!(parsed.sensor_name, "Core (Tctl/Tdie)");
        assert_eq!(parsed.value, 48.5);
        assert!(parse_reading("BEGIN").is_none());
    }

    #[test]
    fn picks_cpu_temperature_in_python_order() {
        let amd = [reading("Cpu", "Temperature", "Core (Tctl/Tdie)", 52.0)];
        assert_eq!(cpu_temperature(&amd), 52.0);
        let intel = [
            reading("Cpu", "Temperature", "Core #1", 40.0),
            reading("Cpu", "Temperature", "CPU Package", 55.0),
            reading("Cpu", "Temperature", "Core Max", 58.0),
            reading("Cpu", "Temperature", "Core Average", 45.0),
        ];
        assert_eq!(cpu_temperature(&intel), 45.0);
        let without_driver = [reading("Cpu", "Temperature", "Core (Tctl/Tdie)", 0.0)];
        assert!(cpu_temperature(&without_driver).is_nan());
    }

    #[test]
    fn picks_cpu_fan() {
        let fans = [reading("SuperIO", "Control", "Fan #1", 30.0), reading("SuperIO", "Control", "Fan #2", 45.0)];
        assert_eq!(cpu_fan_percent(&fans, ""), 45.0);
        assert_eq!(cpu_fan_percent(&fans, "Board/Fan #1"), 30.0);
        assert!(cpu_fan_percent(&[], "").is_nan());
    }

    #[test]
    fn encodes_base64_like_powershell() {
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"Ma"), "TWE=");
        assert_eq!(base64_encode(b"M"), "TQ==");
        assert_eq!(encode_command("ls"), "bABzAA==");
    }
}
