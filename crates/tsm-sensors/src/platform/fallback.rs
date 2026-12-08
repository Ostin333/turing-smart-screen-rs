// SPDX-License-Identifier: GPL-3.0-or-later

use crate::FanInfo;

pub fn fans() -> Vec<FanInfo> {
    Vec::new()
}

pub fn cpu_temperature() -> f64 {
    f64::NAN
}

pub fn amd_temperature() -> f64 {
    f64::NAN
}

pub fn amd_frequency() -> f64 {
    f64::NAN
}

pub fn amd_fan_percent() -> f64 {
    f64::NAN
}
