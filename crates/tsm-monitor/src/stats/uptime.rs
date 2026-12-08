// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::format::timedelta_string;

const STATIC_UPTIME_SECONDS: u64 = 4_294_036;

pub struct UptimeStats {
    theme: Value,
}

impl UptimeStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["UPTIME"].clone() }
    }
}

impl StatJob for UptimeStats {
    fn name(&self) -> &'static str {
        "SystemUptime_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let seconds = if context.uses_fake_sensors() { STATIC_UPTIME_SECONDS } else { sysinfo::System::uptime().unwrap_or_default() };
        let screen = &context.screen;
        screen.display_themed_value(&self.theme["SECONDS"]["TEXT"], Some(&seconds.to_string()), 0, "");
        screen.display_themed_value(&self.theme["FORMATTED"]["TEXT"], Some(&timedelta_string(seconds)), 0, "");
    }
}
