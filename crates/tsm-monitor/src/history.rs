// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;
use tsm_core::theme::ValueExt;

pub const DEFAULT_HISTORY_SIZE: usize = 10;

#[derive(Debug, Default, Clone)]
pub struct History {
    values: Vec<f64>,
}

impl History {
    pub fn record(&mut self, value: f64, line_graph_theme: &Value) {
        let size = line_graph_theme["HISTORY_SIZE"].i64_or(DEFAULT_HISTORY_SIZE as i64).max(0) as usize;
        self.record_with_size(value, size);
    }

    pub fn record_with_size(&mut self, value: f64, size: usize) {
        if self.values.len() != size {
            self.values = vec![f64::NAN; size];
        }
        if !self.values.is_empty() {
            self.values.remove(0);
            self.values.push(value);
        }
    }

    pub fn values(&self) -> &[f64] {
        &self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_fixed_size_window_with_nan_prefix() {
        let mut history = History::default();
        history.record_with_size(1.0, 3);
        history.record_with_size(2.0, 3);
        assert!(history.values()[0].is_nan());
        assert_eq!(&history.values()[1..], &[1.0, 2.0]);
        history.record_with_size(3.0, 3);
        history.record_with_size(4.0, 3);
        assert_eq!(history.values(), &[2.0, 3.0, 4.0]);
    }

    #[test]
    fn resizing_resets_history() {
        let mut history = History::default();
        history.record_with_size(1.0, 2);
        history.record_with_size(2.0, 4);
        assert_eq!(history.values().iter().filter(|v| v.is_nan()).count(), 3);
    }
}
