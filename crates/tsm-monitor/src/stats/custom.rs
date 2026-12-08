// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::custom_sensors::{CustomSensor, create_custom_sensor};
use crate::format::python_float_string;

pub struct CustomStats {
    theme: Value,
    sensors: HashMap<String, Box<dyn CustomSensor>>,
}

impl CustomStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["CUSTOM"].clone(), sensors: HashMap::new() }
    }
}

fn optional(theme: &Value, key: &str) -> Option<Value> {
    match &theme[key] {
        Value::Null => None,
        other => Some(other.clone()),
    }
}

impl StatJob for CustomStats {
    fn name(&self) -> &'static str {
        "Custom_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let Some(entries) = self.theme.as_mapping() else {
            return;
        };
        let screen = &context.screen;
        for (key, stat_theme) in entries {
            let Some(name) = key.as_str().filter(|name| *name != "INTERVAL") else {
                continue;
            };
            if !self.sensors.contains_key(name) {
                let Some(sensor) = create_custom_sensor(name) else {
                    tracing::error!(
                        "Error loading custom sensor class {name} from the custom sensors registry: not found"
                    );
                    return;
                };
                self.sensors.insert(name.to_owned(), sensor);
            }
            let Some(sensor) = self.sensors.get_mut(name) else {
                return;
            };
            let numeric_value = sensor.as_numeric();
            let string_value = sensor
                .as_string()
                .or_else(|| Some(numeric_value.map_or_else(|| "None".to_owned(), python_float_string)));
            let last_values = sensor.last_values();

            if let (Some(text_theme), Some(text)) = (optional(stat_theme, "TEXT"), &string_value) {
                screen.display_themed_value(&text_theme, Some(text), 0, "");
            }
            let numeric = numeric_value.filter(|value| !value.is_nan());
            if let (Some(graph_theme), Some(value)) = (optional(stat_theme, "GRAPH"), numeric) {
                screen.display_themed_progress_bar(&graph_theme, value);
            }
            if let (Some(radial_theme), Some(value), Some(text)) =
                (optional(stat_theme, "RADIAL"), numeric, &string_value)
            {
                screen.display_themed_radial_bar(&radial_theme, value, &python_float_string(value), 0, "", Some(text));
            }
            if let (Some(line_theme), Some(values)) = (optional(stat_theme, "LINE_GRAPH"), &last_values) {
                screen.display_themed_line_graph(&line_theme, values);
            }
        }
    }
}
