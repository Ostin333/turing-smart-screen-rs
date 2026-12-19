// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;

use super::{StatJob, StatsContext, interval_of};
use crate::format::bytes_to_human;
use crate::history::History;
use crate::screen::Screen;
use crate::themed::rate_text;

#[derive(Default)]
struct InterfaceHistory {
    upload: History,
    download: History,
}

pub struct NetStats {
    theme: Value,
    wlo: InterfaceHistory,
    eth: InterfaceHistory,
    all: InterfaceHistory,
}

impl NetStats {
    pub fn new(stats: &Value) -> Self {
        Self {
            theme: stats["NET"].clone(),
            wlo: InterfaceHistory::default(),
            eth: InterfaceHistory::default(),
            all: InterfaceHistory::default(),
        }
    }
}

fn combined(wlo_card: &str, wlo: tsm_sensors::NetStats, eth_card: &str, eth: tsm_sensors::NetStats) -> tsm_sensors::NetStats {
    if eth_card.is_empty() || eth_card == wlo_card {
        return wlo;
    }
    if wlo_card.is_empty() {
        return eth;
    }
    tsm_sensors::NetStats {
        upload_rate: wlo.upload_rate.saturating_add(eth.upload_rate),
        uploaded: wlo.uploaded.saturating_add(eth.uploaded),
        download_rate: wlo.download_rate.saturating_add(eth.download_rate),
        downloaded: wlo.downloaded.saturating_add(eth.downloaded),
    }
}

fn show_rate(screen: &Screen, theme: &Value, rate: u64) {
    let (text, min_size) = rate_text(theme, rate);
    screen.display_themed_value(theme, Some(&text), min_size, "");
}

fn show_total(screen: &Screen, theme: &Value, amount: u64) {
    screen.display_themed_value(theme, Some(&bytes_to_human(amount)), 6, "");
}

fn show_interface(screen: &Screen, theme: &Value, history: &mut InterfaceHistory, stats: tsm_sensors::NetStats) {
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
        let wlo_card = &context.config.config.wlo;
        let eth_card = &context.config.config.eth;
        let wlo = context.sensors.net_stats(wlo_card, interval);
        let eth = context.sensors.net_stats(eth_card, interval);
        let screen = &context.screen;
        show_interface(screen, &self.theme["WLO"], &mut self.wlo, wlo);
        show_interface(screen, &self.theme["ETH"], &mut self.eth, eth);
        show_interface(screen, &self.theme["ALL"], &mut self.all, combined(wlo_card, wlo, eth_card, eth));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rates(upload_rate: u64, download_rate: u64) -> tsm_sensors::NetStats {
        tsm_sensors::NetStats { upload_rate, uploaded: 0, download_rate, downloaded: 0 }
    }

    #[test]
    fn all_interfaces_sum_distinct_cards_only() {
        assert_eq!(combined("Wi-Fi", rates(1, 2), "Ethernet", rates(10, 20)), rates(11, 22));
        assert_eq!(combined("Wi-Fi", rates(1, 2), "", rates(10, 20)), rates(1, 2));
        assert_eq!(combined("", rates(1, 2), "Ethernet", rates(10, 20)), rates(10, 20));
        assert_eq!(combined("Ethernet", rates(1, 2), "Ethernet", rates(1, 2)), rates(1, 2));
        assert_eq!(combined("", rates(5, 5), "", rates(5, 5)), rates(5, 5));
    }
}
