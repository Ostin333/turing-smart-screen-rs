// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use chrono::{Local, Timelike};
use serde_yaml_ng::Value;
use tsm_core::theme::ValueExt;

use super::{StatJob, StatsContext, interval_of};
use crate::format::capitalize;

const MINIMUM_INTERVAL_SECONDS: f64 = 300.0;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

const SECTIONS: [(&str, &str); 5] = [
    ("TEMPERATURE", "TEXT"),
    ("TEMPERATURE_FELT", "TEXT"),
    ("UPDATE_TIME", "TEXT"),
    ("HUMIDITY", "TEXT"),
    ("WEATHER_DESCRIPTION", "TEXT"),
];

#[derive(Default)]
struct WeatherReport {
    temperature: Option<String>,
    felt: Option<String>,
    time: Option<String>,
    humidity: Option<String>,
    description: Option<String>,
}

pub struct WeatherStats {
    theme: Value,
}

impl WeatherStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["WEATHER"].clone() }
    }
}

fn degree_symbol(units: &str) -> &'static str {
    match units {
        "metric" => "\u{b0}C",
        "imperial" => "\u{b0}F",
        "standard" => "\u{b0}K",
        _ => "\u{b0}?",
    }
}

fn static_report() -> WeatherReport {
    WeatherReport {
        temperature: Some("17.5\u{b0}C".to_owned()),
        felt: Some("(17.2\u{b0}C)".to_owned()),
        description: Some("Cloudy".to_owned()),
        time: Some("@15:33".to_owned()),
        humidity: Some("45%".to_owned()),
    }
}

fn request(url: &str) -> Result<(u16, serde_json::Value), String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(|error| error.to_string())?;
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().map_err(|error| error.to_string())?;
    let json = serde_json::from_str(&body).unwrap_or(serde_json::Value::Null);
    Ok((status, json))
}

fn parse_current(data: &serde_json::Value, degree: &str) -> Option<WeatherReport> {
    let current = data.get("current")?;
    let now = Local::now();
    Some(WeatherReport {
        temperature: Some(format!("{:.1}{degree}", current.get("temp")?.as_f64()?)),
        felt: Some(format!("({:.1}{degree})", current.get("feels_like")?.as_f64()?)),
        description: Some(capitalize(current.get("weather")?.get(0)?.get("description")?.as_str()?)),
        humidity: Some(format!("{:.0}%", current.get("humidity")?.as_f64()?)),
        time: Some(format!("@{:02}:{:02}", now.hour(), now.minute())),
    })
}

fn fetch_report(context: &StatsContext) -> WeatherReport {
    let config = &context.config.config;
    if config.weather_api_key.is_empty() {
        tracing::warn!("No OpenWeatherMap API key provided in config.yaml");
        return WeatherReport { description: Some("No OpenWeatherMap API key".to_owned()), ..Default::default() };
    }
    let degree = degree_symbol(&config.weather_units);
    let url = format!(
        "https://api.openweathermap.org/data/3.0/onecall?lat={}&lon={}&exclude=minutely,hourly,daily,alerts&appid={}&units={}&lang={}",
        config.weather_latitude,
        config.weather_longitude,
        config.weather_api_key,
        config.weather_units,
        config.weather_language
    );
    match request(&url) {
        Ok((200, data)) => parse_current(&data, degree).unwrap_or_else(|| {
            tracing::error!("Error fetching OpenWeatherMap API: unexpected response format");
            WeatherReport {
                description: Some("Error fetching OpenWeatherMap API".to_owned()),
                ..Default::default()
            }
        }),
        Ok((status, data)) => {
            tracing::error!("Error {status} fetching OpenWeatherMap API:");
            WeatherReport {
                description: data.get("message").and_then(|message| message.as_str()).map(str::to_owned),
                ..Default::default()
            }
        }
        Err(error) => {
            tracing::error!("Error fetching OpenWeatherMap API: {error}");
            WeatherReport {
                description: Some("Error fetching OpenWeatherMap API".to_owned()),
                ..Default::default()
            }
        }
    }
}

impl StatJob for WeatherStats {
    fn name(&self) -> &'static str {
        "Weather_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme).max(MINIMUM_INTERVAL_SECONDS)
    }

    fn run(&mut self, context: &StatsContext) {
        let activated = SECTIONS
            .iter()
            .any(|(section, part)| self.theme[*section][*part]["SHOW"].bool_or(false));
        if !activated {
            return;
        }
        let report = if context.uses_fake_sensors() { static_report() } else { fetch_report(context) };
        let screen = &context.screen;
        let theme = &self.theme;
        screen.display_themed_value(&theme["TEMPERATURE"]["TEXT"], report.temperature.as_deref(), 0, "");
        screen.display_themed_value(&theme["TEMPERATURE_FELT"]["TEXT"], report.felt.as_deref(), 0, "");
        screen.display_themed_value(&theme["UPDATE_TIME"]["TEXT"], report.time.as_deref(), 0, "");
        screen.display_themed_value(&theme["HUMIDITY"]["TEXT"], report.humidity.as_deref(), 0, "");
        screen.display_themed_value(&theme["WEATHER_DESCRIPTION"]["TEXT"], report.description.as_deref(), 0, "");
    }
}
