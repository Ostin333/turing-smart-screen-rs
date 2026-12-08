// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, disable_if_shown, interval_of};
use crate::format::{format_fixed, trunc_int};
use crate::history::History;

const METRIC_PARTS: [&str; 4] = ["TEXT", "RADIAL", "GRAPH", "LINE_GRAPH"];

pub struct GpuStats {
    theme: Value,
    percentage: History,
    memory_percentage: History,
    temperature: History,
    fps: History,
    fan_speed: History,
    frequency: History,
    reported_values: ReportedValues,
}

#[derive(Default)]
struct ReportedValues(HashSet<&'static str>);

impl ReportedValues {
    fn never_reported(&mut self, metric: &'static str, missing: bool) -> bool {
        if !missing {
            self.0.insert(metric);
        }
        missing && !self.0.contains(metric)
    }
}

impl GpuStats {
    pub fn new(stats: &Value) -> Self {
        Self {
            theme: stats["GPU"].clone(),
            percentage: History::default(),
            memory_percentage: History::default(),
            temperature: History::default(),
            fps: History::default(),
            fan_speed: History::default(),
            frequency: History::default(),
            reported_values: ReportedValues::default(),
        }
    }
}

impl StatJob for GpuStats {
    fn name(&self) -> &'static str {
        "GPU_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let gpu = context.sensors.gpu_stats();
        let mut load = gpu.load_percent;
        let mut memory_percentage = gpu.memory_percent;
        let mut memory_used_mb = gpu.memory_used_mb;
        let mut total_memory_mb = gpu.memory_total_mb;
        let mut temperature = gpu.temperature;
        let mut fps = context.sensors.gpu_fps();
        let mut fan_percent = context.sensors.gpu_fan_percent();
        let frequency_ghz = context.sensors.gpu_frequency() / 1000.0;
        let reported = &mut self.reported_values;
        let load_unsupported = reported.never_reported("load", load.is_nan());
        let memory_percentage_unsupported = reported.never_reported("memory_percentage", memory_percentage.is_nan());
        let memory_used_unsupported = reported.never_reported("memory_used", memory_used_mb.is_nan());
        let total_memory_unsupported = reported.never_reported("total_memory", total_memory_mb.is_nan());
        let temperature_unsupported = reported.never_reported("temperature", temperature.is_nan());
        let fps_unsupported = reported.never_reported("fps", fps < 0);
        let fan_unsupported = reported.never_reported("fan", fan_percent.is_nan());
        let screen = &context.screen;
        let theme = &mut self.theme;

        self.percentage.record(load, &theme["PERCENTAGE"]["LINE_GRAPH"]);
        self.memory_percentage.record(memory_percentage, &theme["MEMORY_PERCENT"]["LINE_GRAPH"]);
        self.temperature.record(temperature, &theme["TEMPERATURE"]["LINE_GRAPH"]);
        self.fps.record(fps as f64, &theme["FPS"]["LINE_GRAPH"]);
        self.fan_speed.record(fan_percent, &theme["FAN_SPEED"]["LINE_GRAPH"]);
        self.frequency.record(frequency_ghz, &theme["FREQUENCY"]["LINE_GRAPH"]);

        if memory_percentage.is_nan() {
            memory_percentage = 0.0;
        }
        if memory_used_mb.is_nan() {
            memory_used_mb = 0.0;
        }
        if memory_percentage_unsupported {
            disable_if_shown(
                &mut theme["MEMORY"],
                &["GRAPH", "RADIAL"],
                "Your GPU memory relative usage (%) is not supported yet",
            );
        }
        if memory_used_unsupported {
            disable_if_shown(
                &mut theme["MEMORY"],
                &["TEXT"],
                "Your GPU memory absolute usage (M) is not supported yet",
            );
        }
        screen.display_themed_progress_bar(&theme["MEMORY"]["GRAPH"], memory_percentage);
        screen.display_themed_percent_radial_bar(&theme["MEMORY"]["RADIAL"], memory_percentage);
        screen.display_themed_value(
            &theme["MEMORY"]["TEXT"],
            Some(&trunc_int(memory_used_mb).to_string()),
            5,
            " M",
        );

        if load.is_nan() {
            load = 0.0;
        }
        if load_unsupported {
            disable_if_shown(&mut theme["PERCENTAGE"], &METRIC_PARTS, "Your GPU load is not supported yet");
        }
        screen.display_themed_progress_bar(&theme["PERCENTAGE"]["GRAPH"], load);
        screen.display_themed_percent_radial_bar(&theme["PERCENTAGE"]["RADIAL"], load);
        screen.display_themed_percent_value(&theme["PERCENTAGE"]["TEXT"], load);
        screen.display_themed_line_graph(&theme["PERCENTAGE"]["LINE_GRAPH"], self.percentage.values());

        if memory_percentage_unsupported {
            disable_if_shown(
                &mut theme["MEMORY_PERCENT"],
                &METRIC_PARTS,
                "Your GPU memory relative usage (%) is not supported yet",
            );
        }
        screen.display_themed_progress_bar(&theme["MEMORY_PERCENT"]["GRAPH"], memory_percentage);
        screen.display_themed_percent_radial_bar(&theme["MEMORY_PERCENT"]["RADIAL"], memory_percentage);
        screen.display_themed_percent_value(&theme["MEMORY_PERCENT"]["TEXT"], memory_percentage);
        screen.display_themed_line_graph(&theme["MEMORY_PERCENT"]["LINE_GRAPH"], self.memory_percentage.values());

        if memory_used_unsupported {
            disable_if_shown(
                &mut theme["MEMORY_USED"],
                &["TEXT"],
                "Your GPU memory absolute usage (M) is not supported yet",
            );
        }
        screen.display_themed_value(
            &theme["MEMORY_USED"]["TEXT"],
            Some(&trunc_int(memory_used_mb).to_string()),
            5,
            " M",
        );

        if total_memory_mb.is_nan() {
            total_memory_mb = 0.0;
        }
        if total_memory_unsupported {
            disable_if_shown(
                &mut theme["MEMORY_TOTAL"],
                &["TEXT"],
                "Your GPU total memory capacity (M) is not supported yet",
            );
        }
        screen.display_themed_value(
            &theme["MEMORY_TOTAL"]["TEXT"],
            Some(&trunc_int(total_memory_mb).to_string()),
            5,
            " M",
        );

        if temperature.is_nan() {
            temperature = 0.0;
        }
        if temperature_unsupported {
            disable_if_shown(&mut theme["TEMPERATURE"], &METRIC_PARTS, "Your GPU temperature is not supported yet");
        }
        screen.display_themed_temperature_value(&theme["TEMPERATURE"]["TEXT"], temperature);
        screen.display_themed_progress_bar(&theme["TEMPERATURE"]["GRAPH"], temperature);
        screen.display_themed_temperature_radial_bar(&theme["TEMPERATURE"]["RADIAL"], temperature);
        screen.display_themed_line_graph(&theme["TEMPERATURE"]["LINE_GRAPH"], self.temperature.values());

        if fps < 0 {
            fps = 0;
        }
        if fps_unsupported {
            disable_if_shown(&mut theme["FPS"], &METRIC_PARTS, "Your GPU FPS is not supported yet");
        }
        screen.display_themed_progress_bar(&theme["FPS"]["GRAPH"], fps as f64);
        screen.display_themed_value(&theme["FPS"]["TEXT"], Some(&fps.to_string()), 4, " FPS");
        screen.display_themed_radial_bar(&theme["FPS"]["RADIAL"], fps as f64, &fps.to_string(), 4, " FPS", None);
        screen.display_themed_line_graph(&theme["FPS"]["LINE_GRAPH"], self.fps.values());

        if fan_percent.is_nan() {
            fan_percent = 0.0;
        }
        if fan_unsupported {
            disable_if_shown(&mut theme["FAN_SPEED"], &METRIC_PARTS, "Your GPU Fan Speed is not supported yet");
        }
        screen.display_themed_percent_value(&theme["FAN_SPEED"]["TEXT"], fan_percent);
        screen.display_themed_progress_bar(&theme["FAN_SPEED"]["GRAPH"], fan_percent);
        screen.display_themed_percent_radial_bar(&theme["FAN_SPEED"]["RADIAL"], fan_percent);
        screen.display_themed_line_graph(&theme["FAN_SPEED"]["LINE_GRAPH"], self.fan_speed.values());

        let frequency_label = format_fixed(frequency_ghz, 2);
        screen.display_themed_value(&theme["FREQUENCY"]["TEXT"], Some(&frequency_label), 4, " GHz");
        screen.display_themed_progress_bar(&theme["FREQUENCY"]["GRAPH"], frequency_ghz);
        screen.display_themed_radial_bar(
            &theme["FREQUENCY"]["RADIAL"],
            frequency_ghz,
            &frequency_label,
            4,
            " GHz",
            None,
        );
        screen.display_themed_line_graph(&theme["FREQUENCY"]["LINE_GRAPH"], self.frequency.values());
    }
}
