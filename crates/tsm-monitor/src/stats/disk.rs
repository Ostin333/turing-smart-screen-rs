// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::history::History;
use crate::screen::Screen;
use crate::themed::rate_text;

const GIGABYTE: u64 = 1_000_000_000;

pub struct DiskStats {
    theme: Value,
    usage: History,
    read: History,
    write: History,
}

impl DiskStats {
    pub fn new(stats: &Value) -> Self {
        Self {
            theme: stats["DISK"].clone(),
            usage: History::default(),
            read: History::default(),
            write: History::default(),
        }
    }
}

fn show_throughput(screen: &Screen, theme: &Value, history: &mut History, rate: u64) {
    history.record(rate as f64, &theme["LINE_GRAPH"]);
    let (text, min_size) = rate_text(&theme["TEXT"], rate);
    screen.display_themed_value(&theme["TEXT"], Some(&text), min_size, "");
    screen.display_themed_line_graph(&theme["LINE_GRAPH"], history.values());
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

        if theme["READ"].is_mapping() || theme["WRITE"].is_mapping() {
            let io = sensors.disk_io();
            show_throughput(screen, &theme["READ"], &mut self.read, io.read_rate);
            show_throughput(screen, &theme["WRITE"], &mut self.write, io.write_rate);
        }
    }
}
