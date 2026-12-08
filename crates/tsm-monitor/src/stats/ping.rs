// SPDX-License-Identifier: GPL-3.0-or-later

use std::net::{IpAddr, ToSocketAddrs};
use std::time::Duration;

use serde_yaml_ng::Value;
use tsm_core::HwSensors;

use super::{StatJob, StatsContext, interval_of};
use crate::format::trunc_int;
use crate::history::History;

const PING_TIMEOUT: Duration = Duration::from_secs(4);
const PING_PAYLOAD: [u8; 32] = [0; 32];

pub struct PingStats {
    theme: Value,
    history: History,
}

impl PingStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["PING"].clone(), history: History::default() }
    }
}

fn resolve(destination: &str) -> Option<IpAddr> {
    if let Ok(address) = destination.parse() {
        return Some(address);
    }
    (destination, 0).to_socket_addrs().ok()?.next().map(|socket| socket.ip())
}

fn ping_milliseconds(destination: &str) -> Option<f64> {
    let Some(address) = resolve(destination) else {
        tracing::debug!("Cannot resolve ping destination {destination}");
        return None;
    };
    match ping_rs::send_ping(&address, PING_TIMEOUT, &PING_PAYLOAD, None) {
        Ok(reply) => Some(f64::from(reply.rtt)),
        Err(error) => {
            tracing::debug!("Ping to {destination} failed: {error:?}");
            None
        }
    }
}

impl StatJob for PingStats {
    fn name(&self) -> &'static str {
        "Ping_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let delay = match context.hw_sensors() {
            HwSensors::Static => Some(50.0),
            HwSensors::Stub => Some(f64::from(fastrand::u32(5..=120))),
            _ => ping_milliseconds(&context.config.config.ping),
        };
        let screen = &context.screen;
        let Some(delay) = delay else {
            self.history.record(f64::NAN, &self.theme["LINE_GRAPH"]);
            screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
            return;
        };
        self.history.record(delay, &self.theme["LINE_GRAPH"]);
        let label = trunc_int(delay).to_string();
        screen.display_themed_progress_bar(&self.theme["GRAPH"], delay);
        screen.display_themed_radial_bar(&self.theme["RADIAL"], trunc_int(delay) as f64, &label, 6, "ms", None);
        screen.display_themed_value(&self.theme["TEXT"], Some(&label), 6, "ms");
        screen.display_themed_line_graph(&self.theme["LINE_GRAPH"], self.history.values());
    }
}
