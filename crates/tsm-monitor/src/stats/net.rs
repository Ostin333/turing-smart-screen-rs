// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::format::{bytes_rate_to_human, bytes_to_human};
use crate::history::History;
use crate::screen::Screen;

#[derive(Default)]
struct InterfaceHistory {
    upload: History,
    download: History,
}

pub struct NetStats {
    theme: Value,
    wlo: InterfaceHistory,
    eth: InterfaceHistory,
}

impl NetStats {
    pub fn new(stats: &Value) -> Self {
        Self { theme: stats["NET"].clone(), wlo: InterfaceHistory::default(), eth: InterfaceHistory::default() }
    }
}

fn show_rate(screen: &Screen, theme: &Value, rate: u64) {
    screen.display_themed_value(theme, Some(&bytes_rate_to_human(rate)), 10, "");
}

fn show_total(screen: &Screen, theme: &Value, amount: u64) {
    screen.display_themed_value(theme, Some(&bytes_to_human(amount)), 6, "");
}

fn show_interface(
    context: &StatsContext,
    theme: &Value,
    history: &mut InterfaceHistory,
    interface: &str,
    interval: f64,
) {
    let stats = context.sensors.net_stats(interface, interval);
    let screen = &context.screen;

    history.upload.record(stats.upload_rate as f64, &theme["UPLOAD"]["LINE_GRAPH"]);
    show_rate(screen, &theme["UPLOAD"]["TEXT"], stats.upload_rate);
    show_total(screen, &theme["UPLOADED"]["TEXT"], stats.uploaded);
    screen.display_themed_line_graph(&theme["UPLOAD"]["LINE_GRAPH"], history.upload.values());

    history.download.record(stats.download_rate as f64, &theme["DOWNLOAD"]["LINE_GRAPH"]);
    show_rate(screen, &theme["DOWNLOAD"]["TEXT"], stats.download_rate);
    show_total(screen, &theme["DOWNLOADED"]["TEXT"], stats.downloaded);
    screen.display_themed_line_graph(&theme["DOWNLOAD"]["LINE_GRAPH"], history.download.values());
}

impl StatJob for NetStats {
    fn name(&self) -> &'static str {
        "Net_Stats"
    }

    fn interval_seconds(&self) -> f64 {
        interval_of(&self.theme)
    }

    fn run(&mut self, context: &StatsContext) {
        let interval = interval_of(&self.theme);
        let wlo_card = context.config.config.wlo.clone();
        let eth_card = context.config.config.eth.clone();
        show_interface(context, &self.theme["WLO"], &mut self.wlo, &wlo_card, interval);
        show_interface(context, &self.theme["ETH"], &mut self.eth, &eth_card, interval);
    }
}
