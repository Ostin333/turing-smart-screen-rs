// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::history::History;

const GIGABYTE: u64 = 1_000_000_000;

pub struct DiskStats {
    theme: Value,
    usage: History,
}

impl DiskStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["DISK"].clone(), usage: History::default() }
    }
}

impl StatJob for DiskStats {
    fn name(&self) -> &'static str {
        "Disk_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let screen = &context.screen;
        let sensors = &context.sensors;
        let theme = &self.theme;
        let used = sensors.disk_used();
        let free = sensors.disk_free();

        let usage_percent = sensors.disk_usage_percent();
        self.usage.record(usage_percent, &theme["USED"]["LINE_GRAPH"]);
        screen.display_themed_progress_bar(&theme["USED"]["GRAPH"], usage_percent);
        screen.display_themed_percent_radial_bar(&theme["USED"]["RADIAL"], usage_percent);
        screen.display_themed_percent_value(&theme["USED"]["PERCENT_TEXT"], usage_percent);
        screen.display_themed_line_graph(&theme["USED"]["LINE_GRAPH"], self.usage.values());

        screen.display_themed_value(&theme["USED"]["TEXT"], Some(&(used / GIGABYTE).to_string()), 5, " G");
        screen.display_themed_value(
            &theme["TOTAL"]["TEXT"],
            Some(&((free + used) / GIGABYTE).to_string()),
            5,
            " G",
        );
        screen.display_themed_value(&theme["FREE"]["TEXT"], Some(&(free / GIGABYTE).to_string()), 5, " G");
    }
}
