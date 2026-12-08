// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::FanInfo;

const HWMON_ROOT: &str = "/sys/class/hwmon";
const DRM_ROOT: &str = "/sys/class/drm";
const AMD_VENDOR_ID: &str = "0x1002";
const CPU_TEMPERATURE_DRIVERS: [&str; 4] = ["coretemp", "k10temp", "cpu_thermal", "zenpower"];

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_owned())
}

fn read_i64(path: &Path) -> Option<i64> {
    read_trimmed(path)?.parse().ok()
}

fn sorted_children(dir: &Path) -> Vec<PathBuf> {
    let mut children: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .collect(),
        Err(_) => Vec::new(),
    };
    children.sort();
    children
}

fn hwmon_dirs() -> Vec<PathBuf> {
    sorted_children(Path::new(HWMON_ROOT))
        .into_iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("hwmon"))
        })
        .collect()
}

fn bases_with_prefix(dir: &Path, prefix: &str) -> BTreeSet<PathBuf> {
    sorted_children(dir)
        .into_iter()
        .filter_map(|path| {
            let file_name = path.file_name()?.to_str()?.to_owned();
            if !file_name.starts_with(prefix) {
                return None;
            }
            let (stem, _) = file_name.split_once('_')?;
            Some(dir.join(stem))
        })
        .collect()
}

fn with_suffix(base: &Path, suffix: &str) -> PathBuf {
    let mut raw = base.as_os_str().to_owned();
    raw.push(suffix);
    PathBuf::from(raw)
}

fn fan_bases() -> Vec<PathBuf> {
    let mut bases = BTreeSet::new();
    for dir in hwmon_dirs() {
        bases.extend(bases_with_prefix(&dir, "fan"));
    }
    if bases.is_empty() {
        for dir in hwmon_dirs() {
            bases.extend(bases_with_prefix(&dir.join("device"), "fan"));
        }
    }
    bases.into_iter().collect()
}

fn fan_percent_of(base: &Path, current_rpm: i64) -> Option<f64> {
    let max_rpm = read_i64(&with_suffix(base, "_max")).filter(|value| *value != 0);
    let max_rpm = max_rpm.unwrap_or(if current_rpm > 2200 {
        3000
    } else if current_rpm > 1500 {
        2200
    } else {
        1500
    });
    let min_rpm = read_i64(&with_suffix(base, "_min")).unwrap_or(0);
    if max_rpm == min_rpm {
        return None;
    }
    Some((((current_rpm - min_rpm) as f64 / (max_rpm - min_rpm) as f64) * 100.0).trunc())
}

pub fn fans() -> Vec<FanInfo> {
    let mut result = Vec::new();
    for base in fan_bases() {
        let Some(current_rpm) = read_i64(&with_suffix(&base, "_input")) else {
            continue;
        };
        let Some(percent) = fan_percent_of(&base, current_rpm) else {
            continue;
        };
        let parent = base.parent().unwrap_or(Path::new(""));
        let controller = read_trimmed(&parent.join("name")).unwrap_or_default();
        let label = read_trimmed(&with_suffix(&base, "_label")).unwrap_or_else(|| {
            base.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        result.push(FanInfo {
            controller,
            label,
            percent,
            rpm: current_rpm as f64,
        });
    }
    result
}

fn first_temperature(hwmon: &Path) -> Option<f64> {
    bases_with_prefix(hwmon, "temp")
        .into_iter()
        .find_map(|base| read_i64(&with_suffix(&base, "_input")).map(|milli| milli as f64 / 1000.0))
}

pub fn cpu_temperature() -> f64 {
    let dirs = hwmon_dirs();
    for driver in CPU_TEMPERATURE_DRIVERS {
        for dir in &dirs {
            if read_trimmed(&dir.join("name")).as_deref() == Some(driver) {
                if let Some(value) = first_temperature(dir) {
                    return value;
                }
            }
        }
    }
    f64::NAN
}

fn amd_device() -> Option<PathBuf> {
    sorted_children(Path::new(DRM_ROOT))
        .into_iter()
        .find_map(|card| {
            let name = card.file_name()?.to_str()?;
            let is_card = name
                .strip_prefix("card")
                .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()));
            if !is_card {
                return None;
            }
            let device = card.join("device");
            (read_trimmed(&device.join("vendor")).as_deref() == Some(AMD_VENDOR_ID))
                .then_some(device)
        })
}

fn amd_hwmon() -> Option<PathBuf> {
    let device = amd_device()?;
    sorted_children(&device.join("hwmon")).into_iter().next()
}

pub fn amd_temperature() -> f64 {
    amd_hwmon()
        .and_then(|dir| read_i64(&dir.join("temp1_input")))
        .map_or(f64::NAN, |milli| milli as f64 / 1000.0)
}

fn amd_active_dpm_clock(device: &Path) -> Option<f64> {
    let table = fs::read_to_string(device.join("pp_dpm_sclk")).ok()?;
    let line = table.lines().find(|line| line.trim_end().ends_with('*'))?;
    let digits: String = line
        .split(':')
        .nth(1)?
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

pub fn amd_frequency() -> f64 {
    if let Some(hertz) = amd_hwmon().and_then(|dir| read_i64(&dir.join("freq1_input"))) {
        return hertz as f64 / 1_000_000.0;
    }
    amd_device()
        .and_then(|device| amd_active_dpm_clock(&device))
        .unwrap_or(f64::NAN)
}

pub fn amd_fan_percent() -> f64 {
    if let Some(dir) = amd_hwmon() {
        let pwm = read_i64(&dir.join("pwm1"));
        let pwm_max = read_i64(&dir.join("pwm1_max")).unwrap_or(255);
        if let Some(pwm) = pwm.filter(|_| pwm_max > 0) {
            return pwm as f64 / pwm_max as f64 * 100.0;
        }
    }
    f64::NAN
}
