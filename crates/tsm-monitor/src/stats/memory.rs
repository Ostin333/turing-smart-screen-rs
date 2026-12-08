// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::history::History;

const MEGABYTE: u64 = 1024 * 1024;

pub struct MemoryStats {
    theme: Value,
    swap: History,
    virtual_memory: History,
}

impl MemoryStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["MEMORY"].clone(), swap: History::default(), virtual_memory: History::default() }
    }
}

impl StatJob for MemoryStats {
    fn name(&self) -> &'static str {
        "Memory_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let screen = &context.screen;
        let sensors = &context.sensors;
        let theme = &self.theme;

        let swap_percent = sensors.memory_swap_percent();
        self.swap.record(swap_percent, &theme["SWAP"]["LINE_GRAPH"]);
        screen.display_themed_progress_bar(&theme["SWAP"]["GRAPH"], swap_percent);
        screen.display_themed_percent_radial_bar(&theme["SWAP"]["RADIAL"], swap_percent);
        screen.display_themed_line_graph(&theme["SWAP"]["LINE_GRAPH"], self.swap.values());

        let virtual_percent = sensors.memory_virtual_percent();
        self.virtual_memory.record(virtual_percent, &theme["VIRTUAL"]["LINE_GRAPH"]);
        screen.display_themed_progress_bar(&theme["VIRTUAL"]["GRAPH"], virtual_percent);
        screen.display_themed_percent_radial_bar(&theme["VIRTUAL"]["RADIAL"], virtual_percent);
        screen.display_themed_percent_value(&theme["VIRTUAL"]["PERCENT_TEXT"], virtual_percent);
        screen.display_themed_line_graph(&theme["VIRTUAL"]["LINE_GRAPH"], self.virtual_memory.values());

        let used = sensors.memory_virtual_used();
        let free = sensors.memory_virtual_free();
        screen.display_themed_value(&theme["VIRTUAL"]["USED"], Some(&(used / MEGABYTE).to_string()), 5, " M");
        screen.display_themed_value(&theme["VIRTUAL"]["FREE"], Some(&(free / MEGABYTE).to_string()), 5, " M");
        screen.display_themed_value(
            &theme["VIRTUAL"]["TOTAL"],
            Some(&((free + used) / MEGABYTE).to_string()),
            5,
            " M",
        );
    }
}
