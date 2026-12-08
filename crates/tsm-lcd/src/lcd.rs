// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use anyhow::Result;
use tsm_core::{Orientation, Rgb};

use crate::comm::LcdComm;

#[derive(Debug, Clone, PartialEq)]
pub enum TextBackground {
    Color(Rgb),
    Image(PathBuf),
}

impl Default for TextBackground {
    fn default() -> Self {
        Self::Color((255, 255, 255))
    }
}

#[derive(Debug, Clone)]
pub struct Text {
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub font: PathBuf,
    pub font_size: u32,
    pub font_color: Rgb,
    pub background: TextBackground,
    pub align: String,
    pub anchor: String,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            text: String::new(),
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            font: tsm_core::paths::fonts_dir().join("roboto-mono/RobotoMono-Regular.ttf"),
            font_size: 20,
            font_color: (0, 0, 0),
            background: TextBackground::default(),
            align: "left".into(),
            anchor: "la".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProgressBar {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub min_value: f64,
    pub max_value: f64,
    pub value: f64,
    pub bar_color: Rgb,
    pub bar_outline: bool,
    pub background: TextBackground,
    pub reverse_direction: bool,
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            min_value: 0.0,
            max_value: 100.0,
            value: 50.0,
            bar_color: (0, 0, 0),
            bar_outline: true,
            background: TextBackground::default(),
            reverse_direction: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LineGraph {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub values: Vec<f64>,
    pub min_value: f64,
    pub max_value: f64,
    pub autoscale: bool,
    pub line_color: Rgb,
    pub line_width: u32,
    pub graph_axis: bool,
    pub axis_color: Rgb,
    pub axis_font: PathBuf,
    pub axis_font_size: u32,
    pub background: TextBackground,
    pub axis_minmax_decimals: usize,
}

impl Default for LineGraph {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            values: Vec::new(),
            min_value: 0.0,
            max_value: 100.0,
            autoscale: false,
            line_color: (0, 0, 0),
            line_width: 2,
            graph_axis: true,
            axis_color: (0, 0, 0),
            axis_font: tsm_core::paths::fonts_dir().join("roboto/Roboto-Black.ttf"),
            axis_font_size: 10,
            background: TextBackground::default(),
            axis_minmax_decimals: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RadialProgressBar {
    pub xc: i32,
    pub yc: i32,
    pub radius: u32,
    pub bar_width: u32,
    pub min_value: f64,
    pub max_value: f64,
    pub angle_start: f64,
    pub angle_end: f64,
    pub angle_sep: i32,
    pub angle_steps: i32,
    pub clockwise: bool,
    pub value: f64,
    pub text: Option<String>,
    pub with_text: bool,
    pub font: PathBuf,
    pub font_size: u32,
    pub font_color: Rgb,
    pub bar_color: Rgb,
    pub background_color: Rgb,
    pub background_image: Option<PathBuf>,
    pub custom_bbox: (i32, i32, i32, i32),
    pub text_offset: (i32, i32),
    pub bar_background_color: Rgb,
    pub draw_bar_background: bool,
    pub bar_decoration: String,
}

impl Default for RadialProgressBar {
    fn default() -> Self {
        Self {
            xc: 0,
            yc: 0,
            radius: 0,
            bar_width: 0,
            min_value: 0.0,
            max_value: 100.0,
            angle_start: 0.0,
            angle_end: 360.0,
            angle_sep: 5,
            angle_steps: 10,
            clockwise: true,
            value: 50.0,
            text: None,
            with_text: true,
            font: tsm_core::paths::fonts_dir().join("roboto/Roboto-Black.ttf"),
            font_size: 20,
            font_color: (0, 0, 0),
            bar_color: (0, 0, 0),
            background_color: (255, 255, 255),
            background_image: None,
            custom_bbox: (0, 0, 0, 0),
            text_offset: (0, 0),
            bar_background_color: (0, 0, 0),
            draw_bar_background: false,
            bar_decoration: String::new(),
        }
    }
}

pub struct Lcd {
    comm: Box<dyn LcdComm>,
}

impl Lcd {
    pub fn new(comm: Box<dyn LcdComm>) -> Self {
        Self { comm }
    }

    pub fn comm(&mut self) -> &mut dyn LcdComm {
        self.comm.as_mut()
    }

    pub fn width(&self) -> u32 {
        self.comm.size().0
    }

    pub fn height(&self) -> u32 {
        self.comm.size().1
    }

    pub fn orientation(&self) -> Orientation {
        self.comm.orientation()
    }

    pub fn display_bitmap(&mut self, _path: &std::path::Path, _x: i32, _y: i32, _width: u32, _height: u32) -> Result<()> {
        todo!()
    }

    pub fn display_text(&mut self, _text: &Text) -> Result<()> {
        todo!()
    }

    pub fn display_progress_bar(&mut self, _bar: &ProgressBar) -> Result<()> {
        todo!()
    }

    pub fn display_line_graph(&mut self, _graph: &LineGraph) -> Result<()> {
        todo!()
    }

    pub fn display_radial_progress_bar(&mut self, _bar: &RadialProgressBar) -> Result<()> {
        todo!()
    }
}
