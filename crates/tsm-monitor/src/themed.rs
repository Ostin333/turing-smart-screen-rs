// SPDX-License-Identifier: GPL-3.0-or-later

use serde_yaml_ng::Value;
use tsm_core::Theme;
use tsm_core::theme::ValueExt;
use tsm_lcd::{LineGraph, ProgressBar, RadialProgressBar, Text, TextBackground};

use crate::format::{pad_left, trunc_int};
use crate::screen::{ElementSpot, Screen};

const DEFAULT_TEXT_FONT: &str = "roboto-mono/RobotoMono-Regular.ttf";
const DEFAULT_AXIS_FONT: &str = "roboto/Roboto-Black.ttf";

pub fn background(theme: &Theme, data: &Value, default_color: (u8, u8, u8)) -> TextBackground {
    match data["BACKGROUND_IMAGE"].as_str() {
        Some(name) if !name.is_empty() => TextBackground::Image(theme.file(name)),
        _ => TextBackground::Color(data["BACKGROUND_COLOR"].color_or(default_color)),
    }
}

fn tuple_i32<const N: usize>(value: &Value, default: [i32; N]) -> [i32; N] {
    let Value::Sequence(items) = value else {
        return default;
    };
    let mut result = default;
    for (slot, item) in result.iter_mut().zip(items) {
        *slot = item.i64_or(i64::from(*slot)) as i32;
    }
    result
}

pub fn text_from_theme(theme: &Theme, data: &Value, text: String) -> Text {
    Text {
        text,
        x: data["X"].i64_or(0) as i32,
        y: data["Y"].i64_or(0) as i32,
        width: data["WIDTH"].i64_or(0).max(0) as u32,
        height: data["HEIGHT"].i64_or(0).max(0) as u32,
        font: theme.font(data["FONT"].str_or(DEFAULT_TEXT_FONT)),
        font_size: data["FONT_SIZE"].i64_or(10).max(0) as u32,
        font_color: data["FONT_COLOR"].color_or((0, 0, 0)),
        background: background(theme, data, (255, 255, 255)),
        align: data["ALIGN"].str_or("left").to_owned(),
        anchor: data["ANCHOR"].str_or("lt").to_owned(),
    }
}

pub fn formatted_value(data: &Value, value: &str, min_size: usize, unit: &str) -> String {
    let min_size = match &data["MIN_SIZE"] {
        Value::Null => min_size,
        other => other.i64_or(min_size as i64).max(0) as usize,
    };
    let mut text = pad_left(value, min_size);
    if data["SHOW_UNIT"].bool_or(true) && !unit.is_empty() {
        text.push_str(unit);
    }
    text
}

const FIXED_UNIT_RATE_MIN_SIZE: usize = 5;

pub fn rate_text(data: &Value, bytes_per_second: u64) -> (String, usize) {
    match data["RATE_UNIT"].as_str().and_then(|unit| crate::format::bytes_rate_in_unit(bytes_per_second, unit)) {
        Some(text) => (text, FIXED_UNIT_RATE_MIN_SIZE),
        None => (crate::format::bytes_rate_to_human(bytes_per_second), 10),
    }
}

pub fn is_shown(data: &Value) -> bool {
    data["SHOW"].bool_or(false)
}

impl Screen {
    pub fn display_themed_value(&self, data: &Value, value: Option<&str>, min_size: usize, unit: &str) {
        if !is_shown(data) {
            return;
        }
        let Some(value) = value else {
            return;
        };
        let text = text_from_theme(self.theme(), data, formatted_value(data, value, min_size, unit));
        let spot = ElementSpot { kind: "text", x: text.x, y: text.y };
        self.draw_if_changed(spot, &text, |lcd, text| lcd.display_text(text));
    }

    pub fn display_themed_percent_value(&self, data: &Value, value: f64) {
        self.display_themed_value(data, Some(&trunc_int(value).to_string()), 3, "%");
    }

    pub fn display_themed_temperature_value(&self, data: &Value, value: f64) {
        self.display_themed_value(data, Some(&trunc_int(value).to_string()), 3, "\u{b0}C");
    }

    pub fn display_themed_progress_bar(&self, data: &Value, value: f64) {
        if !is_shown(data) {
            return;
        }
        let bar = ProgressBar {
            x: data["X"].i64_or(0) as i32,
            y: data["Y"].i64_or(0) as i32,
            width: data["WIDTH"].i64_or(0).max(0) as u32,
            height: data["HEIGHT"].i64_or(0).max(0) as u32,
            value: trunc_int(value) as f64,
            min_value: data["MIN_VALUE"].f64_or(0.0),
            max_value: data["MAX_VALUE"].f64_or(100.0),
            bar_color: data["BAR_COLOR"].color_or((0, 0, 0)),
            bar_outline: data["BAR_OUTLINE"].bool_or(false),
            bar_image: data["BAR_IMAGE"].as_str().filter(|name| !name.is_empty()).map(|name| self.theme().file(name)),
            bar_image_cap: data["BAR_IMAGE_CAP"].i64_or(0).max(0) as u32,
            background: background(self.theme(), data, (255, 255, 255)),
            reverse_direction: data["REVERSE_DIRECTION"].bool_or(false),
        };
        let spot = ElementSpot { kind: "progress_bar", x: bar.x, y: bar.y };
        self.draw_if_changed(spot, &bar, |lcd, bar| lcd.display_progress_bar(bar));
    }

    pub fn display_themed_radial_bar(
        &self,
        data: &Value,
        value: f64,
        label: &str,
        min_size: usize,
        unit: &str,
        custom_text: Option<&str>,
    ) {
        if !is_shown(data) {
            return;
        }
        let text = if data["SHOW_TEXT"].bool_or(false) {
            match custom_text {
                Some(custom) if !custom.is_empty() => custom.to_owned(),
                _ => formatted_value(data, label, min_size, unit),
            }
        } else {
            String::new()
        };
        let [bbox_left, bbox_top, bbox_right, bbox_bottom] = tuple_i32(&data["CUSTOM_BBOX"], [0; 4]);
        let [offset_x, offset_y] = tuple_i32(&data["TEXT_OFFSET"], [0; 2]);
        let bar = RadialProgressBar {
            xc: data["X"].i64_or(0) as i32,
            yc: data["Y"].i64_or(0) as i32,
            radius: data["RADIUS"].i64_or(1).max(0) as u32,
            bar_width: data["WIDTH"].i64_or(1).max(0) as u32,
            min_value: data["MIN_VALUE"].f64_or(0.0),
            max_value: data["MAX_VALUE"].f64_or(100.0),
            angle_start: data["ANGLE_START"].f64_or(0.0),
            angle_end: data["ANGLE_END"].f64_or(360.0),
            angle_steps: data["ANGLE_STEPS"].i64_or(1) as i32,
            angle_sep: data["ANGLE_SEP"].i64_or(0) as i32,
            clockwise: data["CLOCKWISE"].bool_or(false),
            value,
            bar_color: data["BAR_COLOR"].color_or((0, 0, 0)),
            text: Some(text),
            with_text: true,
            font: self.theme().font(data["FONT"].str_or(DEFAULT_TEXT_FONT)),
            font_size: data["FONT_SIZE"].i64_or(10).max(0) as u32,
            font_color: data["FONT_COLOR"].color_or((0, 0, 0)),
            background_color: data["BACKGROUND_COLOR"].color_or((0, 0, 0)),
            background_image: match data["BACKGROUND_IMAGE"].as_str() {
                Some(name) if !name.is_empty() => Some(self.theme().file(name)),
                _ => None,
            },
            custom_bbox: (bbox_left, bbox_top, bbox_right, bbox_bottom),
            text_offset: (offset_x, offset_y),
            bar_background_color: data["BAR_BACKGROUND_COLOR"].color_or((0, 0, 0)),
            draw_bar_background: data["DRAW_BAR_BACKGROUND"].bool_or(false),
            bar_decoration: data["BAR_DECORATION"].str_or("").to_owned(),
        };
        let spot = ElementSpot { kind: "radial_bar", x: bar.xc, y: bar.yc };
        self.draw_if_changed(spot, &bar, |lcd, bar| lcd.display_radial_progress_bar(bar));
    }

    pub fn display_themed_percent_radial_bar(&self, data: &Value, value: f64) {
        let integer = trunc_int(value);
        self.display_themed_radial_bar(data, integer as f64, &integer.to_string(), 3, "%", None);
    }

    pub fn display_themed_temperature_radial_bar(&self, data: &Value, value: f64) {
        let integer = trunc_int(value);
        self.display_themed_radial_bar(data, integer as f64, &integer.to_string(), 3, "\u{b0}C", None);
    }

    pub fn display_themed_line_graph(&self, data: &Value, values: &[f64]) {
        if !is_shown(data) {
            return;
        }
        let line_color = data["LINE_COLOR"].color_or((0, 0, 0));
        let graph = LineGraph {
            x: data["X"].i64_or(0) as i32,
            y: data["Y"].i64_or(0) as i32,
            width: data["WIDTH"].i64_or(1).max(0) as u32,
            height: data["HEIGHT"].i64_or(1).max(0) as u32,
            values: values.to_vec(),
            min_value: data["MIN_VALUE"].f64_or(0.0),
            max_value: data["MAX_VALUE"].f64_or(100.0),
            autoscale: data["AUTOSCALE"].bool_or(false),
            line_color,
            line_width: data["LINE_WIDTH"].i64_or(2).max(0) as u32,
            graph_axis: data["AXIS"].bool_or(false),
            axis_color: data["AXIS_COLOR"].color_or(line_color),
            axis_font: self.theme().font(data["AXIS_FONT"].str_or(DEFAULT_AXIS_FONT)),
            axis_font_size: data["AXIS_FONT_SIZE"].i64_or(10).max(0) as u32,
            background: background(self.theme(), data, (0, 0, 0)),
            ..Default::default()
        };
        let spot = ElementSpot { kind: "line_graph", x: graph.x, y: graph.y };
        self.draw_if_changed(spot, &graph, |lcd, graph| lcd.display_line_graph(graph));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(yaml: &str) -> Value {
        serde_yaml_ng::from_str(yaml).unwrap()
    }

    #[test]
    fn value_formatting_matches_python() {
        let plain = data("SHOW: true");
        assert_eq!(formatted_value(&plain, "50", 3, "%"), " 50%");
        assert_eq!(formatted_value(&plain, "2.40", 4, " GHz"), "2.40 GHz");
        assert_eq!(formatted_value(&plain, "1011.8 M/s", 10, ""), "1011.8 M/s");
        assert_eq!(formatted_value(&plain, "5", 10, ""), "         5");
    }

    #[test]
    fn theme_can_override_size_and_hide_unit() {
        let custom = data("SHOW: true\nMIN_SIZE: 5\nSHOW_UNIT: false");
        assert_eq!(formatted_value(&custom, "50", 3, "%"), "   50");
    }

    #[test]
    fn tuples_fall_back_to_defaults() {
        assert_eq!(tuple_i32(&data("[1, 2, 3, 4]"), [0; 4]), [1, 2, 3, 4]);
        assert_eq!(tuple_i32(&Value::Null, [7, 8]), [7, 8]);
    }
}
