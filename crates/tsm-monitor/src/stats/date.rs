// SPDX-License-Identifier: GPL-3.0-or-later

use chrono::{Local, NaiveDateTime, TimeZone};
use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::datetime_format::{format_date, format_time, system_locale};

const STATIC_TIMESTAMP: i64 = 1_694_014_609;

pub struct DateStats {
    theme: Value,
    locale: String,
}

impl DateStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["DATE"].clone(), locale: system_locale() }
    }
}

fn now(use_fixed_moment: bool) -> NaiveDateTime {
    let fixed = use_fixed_moment
        .then(|| Local.timestamp_opt(STATIC_TIMESTAMP, 0).single())
        .flatten();
    fixed.unwrap_or_else(Local::now).naive_local()
}

impl StatJob for DateStats {
    fn name(&self) -> &'static str {
        "Date_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let moment = now(context.uses_fake_sensors());
        let screen = &context.screen;

        let day_theme = &self.theme["DAY"]["TEXT"];
        let day_format = day_theme["FORMAT"].as_str().unwrap_or("medium");
        screen.display_themed_value(day_theme, Some(&format_date(&moment, day_format, &self.locale)), 0, "");

        let hour_theme = &self.theme["HOUR"]["TEXT"];
        let time_format = hour_theme["FORMAT"].as_str().unwrap_or("medium");
        screen.display_themed_value(hour_theme, Some(&format_time(&moment, time_format, &self.locale)), 0, "");
    }
}
