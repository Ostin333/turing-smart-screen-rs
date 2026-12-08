// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, disable_if_shown, interval_of};
use crate::history::History;

const METRIC_PARTS: [&str; 4] = ["TEXT", "RADIAL", "GRAPH", "LINE_GRAPH"];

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
}

impl CpuTemperature {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["TEMPERATURE"].clone(), history: History::default() }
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
        let mut temperature = context.sensors.cpu_temperature();
        self.history.record(temperature, &self.theme["LINE_GRAPH"]);
        if temperature.is_nan() {
            temperature = 0.0;
            disable_if_shown(&mut self.theme, &METRIC_PARTS, "Your CPU temperature is not supported yet");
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
}

impl CpuFanSpeed {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CPU"]["FAN_SPEED"].clone(), history: History::default() }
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
        let mut fan_percent = context.sensors.cpu_fan_percent(fan_name);
        self.history.record(fan_percent, &self.theme["LINE_GRAPH"]);
        if fan_percent.is_nan() {
            fan_percent = 0.0;
            let warning = if cfg!(windows) {
                "Your CPU Fan sensor could not be auto-detected"
            } else {
                "Your CPU Fan sensor could not be auto-detected. Select it from Configuration UI."
            };
            disable_if_shown(&mut self.theme, &METRIC_PARTS, warning);
        }
        let screen = &context.screen;
        screen.display_themed_percent_value(&self.theme["TEXT"], fan_percent);
        screen.display_themed_progress_bar(&self.theme["GRAPH"], fan_percent);
        screen.display_themed_percent_radial_bar(&self.theme["RADIAL"], fan_percent);
        screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
    }
}
