// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;
use tsm_core::theme::ValueExt;

use super::{StatJob, StatsContext, interval_of};
use crate::history::History;

const METRIC_PARTS: [&str; 4] = ["TEXT", "RADIAL", "GRAPH", "LINE_GRAPH"];

#[derive(Default)]
struct Availability {
    reported_missing: bool,
}

impl Availability {
    fn check(&mut self, value: f64, theme: &Value, warning: &str) -> bool {
        if !value.is_nan() {
            self.reported_missing = false;
            return true;
        }
        let shown = METRIC_PARTS.iter().any(|part| theme[*part]["SHOW"].bool_or(false));
        if shown && !self.reported_missing {
            tracing::warn!("{warning}");
            self.reported_missing = true;
        }
        false
    }
}

pub struct CpuPercentage {
    theme: Value,
    history: History,
}

impl CpuPercentage {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["PERCENTAGE"].clone(), history: History::default() }
    }
}

impl StatJob for CpuPercentage {
    fn name(&self) -> &'static str {
        "CPU_Percentage"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let percentage = context.sensors.cpu_percentage(interval_of(&self.theme));
        self.history.record(percentage, &self.theme["LINE_GRAPH"]);
        let screen = &context.screen;
        screen.display_themed_progress_bar(&self.theme["GRAPH"], percentage);
        screen.display_themed_percent_radial_bar(&self.theme["RADIAL"], percentage);
        screen.display_themed_percent_value(&self.theme["TEXT"], percentage);
        screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
    }
}

pub struct CpuFrequency {
    theme: Value,
    history: History,
}

impl CpuFrequency {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["FREQUENCY"].clone(), history: History::default() }
    }
}

impl StatJob for CpuFrequency {
    fn name(&self) -> &'static str {
        "CPU_Frequency"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let frequency_ghz = context.sensors.cpu_frequency() / 1000.0;
        self.history.record(frequency_ghz, &self.theme["LINE_GRAPH"]);
        let screen = &context.screen;
        let label = crate::format::format_fixed(frequency_ghz, 2);
        screen.display_themed_value(&self.theme["TEXT"], Some(&label), 4, " GHz");
        screen.display_themed_progress_bar(&self.theme["GRAPH"], frequency_ghz);
        screen.display_themed_radial_bar(&self.theme["RADIAL"], frequency_ghz, &label, 4, " GHz", None);
        screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
    }
}

pub struct CpuLoad {
    theme: Value,
}

impl CpuLoad {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["LOAD"].clone() }
    }
}

impl StatJob for CpuLoad {
    fn name(&self) -> &'static str {
        "CPU_Load"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let (one, five, fifteen) = context.sensors.cpu_load();
        let screen = &context.screen;
        screen.display_themed_percent_value(&self.theme["ONE"]["TEXT"], one);
        screen.display_themed_percent_value(&self.theme["FIVE"]["TEXT"], five);
        screen.display_themed_percent_value(&self.theme["FIFTEEN"]["TEXT"], fifteen);
    }
}

pub struct CpuTemperature {
    theme: Value,
    history: History,
    availability: Availability,
}

impl CpuTemperature {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["TEMPERATURE"].clone(), history: History::default(), availability: Availability::default() }
    }
}

impl StatJob for CpuTemperature {
    fn name(&self) -> &'static str {
        "CPU_Temperature"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let temperature = context.sensors.cpu_temperature();
        self.history.record(temperature, &self.theme["LINE_GRAPH"]);
        if !self.availability.check(temperature, &self.theme, tsm_sensors::missing_cpu_temperature_reason()) {
            return;
        }
        let screen = &context.screen;
        screen.display_themed_temperature_value(&self.theme["TEXT"], temperature);
        screen.display_themed_progress_bar(&self.theme["GRAPH"], temperature);
        screen.display_themed_temperature_radial_bar(&self.theme["RADIAL"], temperature);
        screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
    }
}

pub struct CpuFanSpeed {
    theme: Value,
    history: History,
    availability: Availability,
}

impl CpuFanSpeed {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["FAN_SPEED"].clone(), history: History::default(), availability: Availability::default() }
    }
}

impl StatJob for CpuFanSpeed {
    fn name(&self) -> &'static str {
        "CPU_FanSpeed"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let fan_name = context.config.config.cpu_fan.as_str();
        let fan_name = if fan_name == "AUTO" { "" } else { fan_name };
        let fan_percent = context.sensors.cpu_fan_percent(fan_name);
        self.history.record(fan_percent, &self.theme["LINE_GRAPH"]);
        let warning = if cfg!(windows) {
            "Your CPU Fan sensor could not be auto-detected"
        } else {
            "Your CPU Fan sensor could not be auto-detected. Select it from Configuration UI."
        };
        if !self.availability.check(fan_percent, &self.theme, warning) {
            return;
        }
        let screen = &context.screen;
        screen.display_themed_percent_value(&self.theme["TEXT"], fan_percent);
        screen.display_themed_progress_bar(&self.theme["GRAPH"], fan_percent);
        screen.display_themed_percent_radial_bar(&self.theme["RADIAL"], fan_percent);
        screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_sensor_is_shown_again_once_it_recovers() {
        let theme: Value = serde_yaml_ng::from_str("TEXT:\n  SHOW: true").unwrap();
        let mut availability = Availability::default();
        assert!(!availability.check(f64::NAN, &theme, "missing"));
        assert!(availability.reported_missing);
        assert!(availability.check(48.5, &theme, "missing"));
        assert!(!availability.reported_missing);
    }
}
