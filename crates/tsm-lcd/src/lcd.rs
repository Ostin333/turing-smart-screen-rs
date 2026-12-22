// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use image::{imageops, RgbImage, RgbaImage};
use tsm_core::{Orientation, Rgb};

use crate::comm::LcdComm;
use self::text_layout::{LoadedFont, TextStyle};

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
    pub bar_image: Option<PathBuf>,
    pub bar_image_cap: u32,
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
            bar_image: None,
            bar_image_cap: 0,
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

fn paste_filled_bar(image: &mut RgbImage, art: &RgbaImage, filled: u32, cap: u32, horizontal: bool, reverse: bool) {
    let (width, height) = image.dimensions();
    let extent = if horizontal { width } else { height };
    if filled == 0 {
        return;
    }
    let cap = cap.min(extent);
    let filled = if cap == 0 { filled } else { filled.max(cap + 2) }.min(extent);
    let starts_at_origin = horizontal != reverse;
    let from_start = |offset: u32| if starts_at_origin { offset } else { extent - 1 - offset };
    for offset in 0..filled {
        let in_cap = offset >= filled - cap;
        let source = from_start(if in_cap { extent - filled + offset } else { offset });
        let target = from_start(offset);
        for across in 0..if horizontal { height } else { width } {
            let (from, to) =
                if horizontal { ((source, across), (target, across)) } else { ((across, source), (across, target)) };
            let [red, green, blue, alpha] = art.get_pixel(from.0, from.1).0;
            let pixel = image.get_pixel_mut(to.0, to.1);
            for (under, over) in pixel.0.iter_mut().zip([red, green, blue]) {
                let blended = u32::from(over) * u32::from(alpha) + u32::from(*under) * (255 - u32::from(alpha));
                *under = ((blended + 127) / 255) as u8;
            }
        }
    }
}

mod raster {
    use image::{Rgb as Pixel, RgbImage};

    use super::Rgb;

    fn pixel(color: Rgb) -> Pixel<u8> {
        Pixel([color.0, color.1, color.2])
    }

    pub fn put(image: &mut RgbImage, x: i32, y: i32, color: Rgb) {
        if x >= 0 && y >= 0 && (x as u32) < image.width() && (y as u32) < image.height() {
            image.put_pixel(x as u32, y as u32, pixel(color));
        }
    }

    pub fn fill_rect(image: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                put(image, x, y, color);
            }
        }
    }

    pub fn rect_outline(image: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        for x in x0..=x1 {
            put(image, x, y0, color);
            put(image, x, y1, color);
        }
        for y in y0..=y1 {
            put(image, x0, y, color);
            put(image, x1, y, color);
        }
    }

    pub fn line(image: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let step_x = if x0 < x1 { 1 } else { -1 };
        let step_y = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        let (mut x, mut y) = (x0, y0);
        loop {
            put(image, x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let doubled = 2 * error;
            if doubled >= dy {
                error += dy;
                x += step_x;
            }
            if doubled <= dx {
                error += dx;
                y += step_y;
            }
        }
    }

    fn round_up(value: f64) -> i32 {
        if value >= 0.0 { (value + 0.5).floor() as i32 } else { -((-value + 0.5).floor() as i32) }
    }

    fn round_down(value: f64) -> i32 {
        if value >= 0.0 { (value - 0.5).ceil() as i32 } else { -((-value - 0.5).ceil() as i32) }
    }

    fn fill_convex_polygon(image: &mut RgbImage, vertices: &[(i32, i32)], color: Rgb) {
        let min_y = vertices.iter().map(|vertex| vertex.1).min().unwrap_or(0);
        let max_y = vertices.iter().map(|vertex| vertex.1).max().unwrap_or(-1);
        for y in min_y..=max_y {
            let mut span_start = f64::INFINITY;
            let mut span_end = f64::NEG_INFINITY;
            for index in 0..vertices.len() {
                let (ax, ay) = vertices[index];
                let (bx, by) = vertices[(index + 1) % vertices.len()];
                if ay == by {
                    if ay == y {
                        span_start = span_start.min(ax.min(bx) as f64);
                        span_end = span_end.max(ax.max(bx) as f64);
                    }
                    continue;
                }
                if y < ay.min(by) || y > ay.max(by) {
                    continue;
                }
                let crossing = ax as f64 + (y - ay) as f64 * (bx - ax) as f64 / (by - ay) as f64;
                span_start = span_start.min(crossing);
                span_end = span_end.max(crossing);
            }
            if span_start <= span_end {
                for x in (span_start + 0.5).floor() as i32..=(span_end + 0.5).floor() as i32 {
                    put(image, x, y, color);
                }
            }
        }
        for index in 0..vertices.len() {
            let (ax, ay) = vertices[index];
            let (bx, by) = vertices[(index + 1) % vertices.len()];
            line(image, ax, ay, bx, by, color);
        }
    }

    pub fn wide_line(image: &mut RgbImage, from: (f64, f64), to: (f64, f64), width: u32, color: Rgb) {
        let (x0, y0, x1, y1) = (from.0 as i32, from.1 as i32, to.0 as i32, to.1 as i32);
        if width <= 1 {
            line(image, x0, y0, x1, y1, color);
            return;
        }
        let dx = (x1 - x0) as f64;
        let dy = (y1 - y0) as f64;
        if dx == 0.0 && dy == 0.0 {
            put(image, x0, y0, color);
            return;
        }
        let long_side = dx.hypot(dy);
        let half_width = (width as f64 - 1.0) / 2.0;
        let ratio_max = round_up(half_width) as f64 / long_side;
        let ratio_min = round_down(half_width) as f64 / long_side;
        let dx_min = round_down(ratio_min * dy);
        let dx_max = round_down(ratio_max * dy);
        let dy_min = round_down(ratio_min * dx);
        let dy_max = round_down(ratio_max * dx);
        let vertices = [
            (x0 - dx_min, y0 + dy_max),
            (x1 - dx_min, y1 + dy_max),
            (x1 + dx_max, y1 - dy_min),
            (x0 + dx_max, y0 - dy_min),
        ];
        fill_convex_polygon(image, &vertices, color);
    }

    pub fn polyline(image: &mut RgbImage, points: &[(f64, f64)], width: u32, color: Rgb) {
        for pair in points.windows(2) {
            wide_line(image, pair[0], pair[1], width, color);
        }
    }

    pub fn filled_ellipse(image: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        if x1 < x0 || y1 < y0 {
            return;
        }
        let center_x = (x0 + x1 + 1) as f64 / 2.0;
        let center_y = (y0 + y1 + 1) as f64 / 2.0;
        let radius_x = (x1 - x0 + 1) as f64 / 2.0;
        let radius_y = (y1 - y0 + 1) as f64 / 2.0;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let offset_x = (x as f64 + 0.5 - center_x) / radius_x;
                let offset_y = (y as f64 + 0.5 - center_y) / radius_y;
                if offset_x * offset_x + offset_y * offset_y <= 1.0 {
                    put(image, x, y, color);
                }
            }
        }
    }

    pub fn arc(image: &mut RgbImage, diameter: u32, start: f64, end: f64, thickness: u32, color: Rgb) {
        let mut sweep_end = end;
        while sweep_end < start {
            sweep_end += 360.0;
        }
        let sweep = sweep_end - start;
        if sweep == 0.0 {
            return;
        }
        let full_circle = sweep >= 360.0;
        let outer = diameter as f64 / 2.0;
        let inner = outer - thickness as f64;
        let start_angle = start.rem_euclid(360.0);
        for y in 0..diameter as i32 {
            for x in 0..diameter as i32 {
                let offset_x = x as f64 + 0.5 - outer;
                let offset_y = y as f64 + 0.5 - outer;
                let distance = offset_x.hypot(offset_y);
                if distance > outer || distance < inner {
                    continue;
                }
                if !full_circle {
                    let angle = offset_y.atan2(offset_x).to_degrees();
                    if (angle - start_angle).rem_euclid(360.0) > sweep {
                        continue;
                    }
                }
                put(image, x, y, color);
            }
        }
    }
}

mod text_layout {
    use std::path::Path;

    use ab_glyph::{point, Font, FontVec, GlyphId, PxScale, ScaleFont};
    use anyhow::{bail, Context, Result};
    use image::RgbImage;

    use super::Rgb;

    const LINE_SPACING: i32 = 4;
    const INK_TOP_TOLERANCE: f32 = 0.3;
    const INK_BOTTOM_TOLERANCE: f32 = 0.25;

    pub struct LoadedFont {
        font: FontVec,
        scale: PxScale,
        unit_scale: f32,
        ascent: i32,
        descent: i32,
    }

    struct LineLayout {
        glyph_positions: Vec<(GlyphId, f32)>,
        advance: i32,
        x_min: i32,
        x_max: i32,
        y_min: i32,
        y_max: i32,
    }

    #[derive(Clone, Copy)]
    pub struct TextStyle<'a> {
        pub position: (f64, f64),
        pub align: &'a str,
        pub anchor: &'a str,
        pub color: Rgb,
    }

    pub struct PlacedLine {
        pub text: String,
        pub left: f64,
        pub top: f64,
    }

    fn round_half_up(value: f64) -> i32 {
        (value + 0.5).floor() as i32
    }

    impl LoadedFont {
        pub fn load(path: &Path, size: u32) -> Result<Self> {
            let bytes = std::fs::read(path).with_context(|| format!("Cannot read font {}", path.display()))?;
            let font = FontVec::try_from_vec(bytes).with_context(|| format!("Invalid font {}", path.display()))?;
            let units_per_em = font.units_per_em().unwrap_or_else(|| font.height_unscaled());
            let scale = PxScale::from(size as f32 * font.height_unscaled() / units_per_em);
            let scaled = font.as_scaled(scale);
            let ascent = scaled.ascent().ceil() as i32;
            let descent = (-scaled.descent()).ceil() as i32;
            Ok(Self { font, scale, unit_scale: size as f32 / units_per_em, ascent, descent })
        }

        fn layout_line(&self, text: &str) -> LineLayout {
            let scaled = self.font.as_scaled(self.scale);
            let mut glyph_positions = Vec::new();
            let mut cursor = 0i32;
            let mut previous: Option<GlyphId> = None;
            for character in text.chars() {
                let id = self.font.glyph_id(character);
                if let Some(previous_id) = previous {
                    cursor += scaled.kern(previous_id, id).round() as i32;
                }
                glyph_positions.push((id, cursor as f32));
                cursor += scaled.h_advance(id).round() as i32;
                previous = Some(id);
            }
            let (mut x_min, mut x_max, mut y_min, mut y_max) = (0, cursor, 0, 0);
            for &(id, position) in &glyph_positions {
                if let Some(outline) = self.font.outline(id) {
                    let bounds = outline.bounds;
                    x_min = x_min.min((bounds.min.x * self.unit_scale + position).floor() as i32);
                    x_max = x_max.max((bounds.max.x * self.unit_scale + position).ceil() as i32);
                    y_max = y_max.max((bounds.min.y * self.unit_scale - INK_TOP_TOLERANCE).ceil() as i32);
                    y_min = y_min.min((bounds.max.y * self.unit_scale - INK_BOTTOM_TOLERANCE).ceil() as i32);
                }
            }
            LineLayout { glyph_positions, advance: cursor, x_min, x_max, y_min, y_max }
        }

        pub fn text_length(&self, text: &str) -> i32 {
            self.layout_line(text).advance
        }

        fn anchor_offsets(&self, layout: &LineLayout, anchor: &str) -> Result<(i32, i32)> {
            let mut characters = anchor.chars();
            let (Some(horizontal), Some(vertical), None) = (characters.next(), characters.next(), characters.next()) else {
                bail!("anchor must be of length 2");
            };
            let anchor_x = match horizontal {
                'l' => 0,
                'm' => round_half_up(layout.advance as f64 / 2.0),
                'r' => layout.advance,
                _ => bail!("anchor not supported for horizontal text: {anchor}"),
            };
            let anchor_y = match vertical {
                'a' => self.ascent,
                't' => layout.y_max,
                'm' => round_half_up((self.ascent - self.descent) as f64 / 2.0),
                's' => 0,
                'b' => layout.y_min,
                'd' => -self.descent,
                _ => bail!("anchor not supported for horizontal text: {anchor}"),
            };
            Ok((anchor_x, anchor_y))
        }

        pub fn line_bbox(&self, text: &str, anchor: &str) -> Result<(i32, i32, i32, i32)> {
            let layout = self.layout_line(text);
            let (anchor_x, anchor_y) = self.anchor_offsets(&layout, anchor)?;
            Ok((layout.x_min - anchor_x, anchor_y - layout.y_max, layout.x_max - anchor_x, anchor_y - layout.y_min))
        }

        pub fn place_lines(&self, text: &str, x: f64, y: f64, align: &str, anchor: &str) -> Result<Vec<PlacedLine>> {
            if !matches!(align, "left" | "center" | "right") {
                bail!("align must be 'left', 'center' or 'right'");
            }
            if anchor.chars().count() != 2 {
                bail!("anchor must be of length 2");
            }
            let lines: Vec<&str> = text.split('\n').collect();
            if lines.len() > 1 && matches!(anchor.chars().nth(1), Some('t' | 'b')) {
                bail!("anchor not supported for multiline text: {anchor}");
            }
            let widths: Vec<i32> = lines.iter().map(|line| self.text_length(line)).collect();
            let max_width = widths.iter().copied().max().unwrap_or(0);
            let line_spacing = self.line_bbox("A", "la")?.3 + LINE_SPACING;
            let line_count = (lines.len() - 1) as f64;
            let mut top = y;
            match anchor.chars().nth(1) {
                Some('m') => top -= line_count * line_spacing as f64 / 2.0,
                Some('d') => top -= line_count * line_spacing as f64,
                _ => {}
            }
            let mut placed = Vec::with_capacity(lines.len());
            for (line, width) in lines.iter().zip(&widths) {
                let difference = (max_width - width) as f64;
                let mut left = x;
                match anchor.chars().next() {
                    Some('m') => left -= difference / 2.0,
                    Some('r') => left -= difference,
                    _ => {}
                }
                match align {
                    "center" => left += difference / 2.0,
                    "right" => left += difference,
                    _ => {}
                }
                placed.push(PlacedLine { text: (*line).to_owned(), left, top });
                top += line_spacing as f64;
            }
            Ok(placed)
        }

        pub fn text_bbox(&self, text: &str, x: f64, y: f64, align: &str, anchor: &str) -> Result<(f64, f64, f64, f64)> {
            let mut union = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for line in self.place_lines(text, x, y, align, anchor)? {
                let (left, top, right, bottom) = self.line_bbox(&line.text, anchor)?;
                union.0 = union.0.min(line.left + left as f64);
                union.1 = union.1.min(line.top + top as f64);
                union.2 = union.2.max(line.left + right as f64);
                union.3 = union.3.max(line.top + bottom as f64);
            }
            Ok(union)
        }

        pub fn draw_text(&self, canvas: &mut RgbImage, canvas_origin: (i32, i32), text: &str, style: &TextStyle) -> Result<()> {
            let TextStyle { position, align, anchor, color } = *style;
            for line in self.place_lines(text, position.0, position.1, align, anchor)? {
                let layout = self.layout_line(&line.text);
                let (anchor_x, anchor_y) = self.anchor_offsets(&layout, anchor)?;
                let origin_x = line.left - anchor_x as f64 - canvas_origin.0 as f64;
                let baseline = line.top + anchor_y as f64 - canvas_origin.1 as f64;
                for &(id, offset) in &layout.glyph_positions {
                    let glyph = id.with_scale_and_position(self.scale, point((origin_x + offset as f64) as f32, baseline as f32));
                    if let Some(outline) = self.font.outline_glyph(glyph) {
                        let bounds = outline.px_bounds();
                        outline.draw(|glyph_x, glyph_y, coverage| {
                            let x = bounds.min.x as i32 + glyph_x as i32;
                            let y = bounds.min.y as i32 + glyph_y as i32;
                            blend(canvas, x, y, color, coverage);
                        });
                    }
                }
            }
            Ok(())
        }
    }

    fn blend(canvas: &mut RgbImage, x: i32, y: i32, color: Rgb, coverage: f32) {
        if x < 0 || y < 0 || x as u32 >= canvas.width() || y as u32 >= canvas.height() {
            return;
        }
        let mask = (coverage.clamp(0.0, 1.0) * 255.0).round() as u32;
        let target = canvas.get_pixel_mut(x as u32, y as u32);
        let ink = [color.0, color.1, color.2];
        for channel in 0..3 {
            let mixed = target[channel] as u32 * (255 - mask) + ink[channel] as u32 * mask + 127;
            target[channel] = (mixed / 255) as u8;
        }
    }
}

pub fn image_to_rgb565(image: &RgbImage, big_endian: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(image.as_raw().len() / 3 * 2);
    for pixel in image.pixels() {
        let [red, green, blue] = pixel.0;
        let value = ((red as u16 >> 3) << 11) | ((green as u16 >> 2) << 5) | (blue as u16 >> 3);
        if big_endian {
            bytes.extend_from_slice(&value.to_be_bytes());
        } else {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    bytes
}

fn crop_padded(image: &RgbImage, left: i32, top: i32, width: u32, height: u32) -> RgbImage {
    let mut cropped = RgbImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let source_x = left + x as i32;
            let source_y = top + y as i32;
            if source_x >= 0 && source_y >= 0 && (source_x as u32) < image.width() && (source_y as u32) < image.height() {
                cropped.put_pixel(x, y, *image.get_pixel(source_x as u32, source_y as u32));
            }
        }
    }
    cropped
}

fn solid_image(width: u32, height: u32, color: Rgb) -> RgbImage {
    RgbImage::from_pixel(width, height, image::Rgb([color.0, color.1, color.2]))
}

pub struct Lcd {
    comm: Box<dyn LcdComm>,
    image_cache: HashMap<PathBuf, Arc<RgbImage>>,
    bar_image_cache: HashMap<(PathBuf, u32, u32), Arc<RgbaImage>>,
    font_cache: HashMap<(PathBuf, u32), Arc<LoadedFont>>,
    text_bbox_cache: HashMap<(i32, i32), (i32, i32, i32, i32)>,
}

impl Lcd {
    pub fn new(comm: Box<dyn LcdComm>) -> Self {
        Self {
            comm,
            image_cache: HashMap::new(),
            bar_image_cache: HashMap::new(),
            font_cache: HashMap::new(),
            text_bbox_cache: HashMap::new(),
        }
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

    pub fn open_image(&mut self, path: &Path) -> Result<Arc<RgbImage>> {
        if let Some(image) = self.image_cache.get(path) {
            return Ok(Arc::clone(image));
        }
        let image = image::open(path).with_context(|| format!("Cannot open image {}", path.display()))?;
        tracing::debug!("Bitmap {} is now loaded in the cache", path.display());
        let image = Arc::new(image.to_rgb8());
        self.image_cache.insert(path.to_path_buf(), Arc::clone(&image));
        Ok(image)
    }

    fn open_bar_image(&mut self, path: &Path, width: u32, height: u32) -> Result<Arc<RgbaImage>> {
        let key = (path.to_path_buf(), width, height);
        if let Some(image) = self.bar_image_cache.get(&key) {
            return Ok(Arc::clone(image));
        }
        let mut image = image::open(path).with_context(|| format!("Cannot open image {}", path.display()))?.to_rgba8();
        if image.dimensions() != (width, height) {
            image = imageops::resize(&image, width, height, imageops::FilterType::CatmullRom);
        }
        let image = Arc::new(image);
        self.bar_image_cache.insert(key, Arc::clone(&image));
        Ok(image)
    }

    pub fn open_font(&mut self, path: &Path, size: u32) -> Result<Arc<LoadedFont>> {
        let key = (path.to_path_buf(), size);
        if let Some(font) = self.font_cache.get(&key) {
            return Ok(Arc::clone(font));
        }
        let font = Arc::new(LoadedFont::load(path, size)?);
        self.font_cache.insert(key, Arc::clone(&font));
        Ok(font)
    }

    fn background_region(&mut self, background: &TextBackground, left: i32, top: i32, width: u32, height: u32) -> Result<RgbImage> {
        match background {
            TextBackground::Color(color) => Ok(solid_image(width, height, *color)),
            TextBackground::Image(path) => {
                let image = self.open_image(path)?;
                Ok(crop_padded(&image, left, top, width, height))
            }
        }
    }

    fn show(&mut self, image: &RgbImage, x: i32, y: i32) -> Result<()> {
        if x < 0 || y < 0 {
            bail!("Image coordinates must be >= 0, got ({x}, {y})");
        }
        self.comm.display_image(image, x as u32, y as u32)
    }

    pub fn display_bitmap(&mut self, path: &Path, x: i32, y: i32, width: u32, height: u32) -> Result<()> {
        let mut image = (*self.open_image(path)?).clone();
        if width != 0 && height != 0 && (width != image.width() || height != image.height()) {
            image = imageops::resize(&image, width, height, imageops::FilterType::CatmullRom);
        }
        let target_width = if width != 0 { width } else { image.width() };
        let target_height = if height != 0 { height } else { image.height() };
        if target_width != image.width() || target_height != image.height() {
            image = crop_padded(&image, 0, 0, target_width, target_height);
        }
        self.show(&image, x, y)
    }

    pub fn display_text(&mut self, request: &Text) -> Result<()> {
        let screen_width = self.width() as i32;
        let screen_height = self.height() as i32;
        if request.x > screen_width {
            bail!("Text \"{}\" X coordinate {} must be <= display width {screen_width}", request.text, request.x);
        }
        if request.y > screen_height {
            bail!("Text \"{}\" Y coordinate {} must be <= display height {screen_height}", request.text, request.y);
        }
        if request.text.is_empty() {
            bail!("Text must not be empty");
        }
        if request.font_size == 0 {
            bail!("Font size must be > 0");
        }

        let mut height = request.height;
        if request.width > 0 && height == 0 {
            height = request.font_size;
        }
        let font = self.open_font(&request.font, request.font_size)?;
        let (mut x, mut y) = (request.x, request.y);

        let (mut left, mut top, mut right, mut bottom);
        if request.width == 0 || height == 0 {
            let bbox = font.text_bbox(&request.text, x as f64, y as f64, &request.align, &request.anchor)?;
            left = bbox.0.floor() as i32;
            top = bbox.1.floor() as i32;
            right = bbox.2.ceil() as i32;
            bottom = bbox.3.ceil() as i32;
            let previous = self.text_bbox_cache.insert((x, y), (left, top, right, bottom));
            if let Some((previous_left, previous_top, previous_right, previous_bottom)) = previous {
                left = left.min(previous_left);
                top = top.min(previous_top);
                right = right.max(previous_right);
                bottom = bottom.max(previous_bottom);
            }
        } else {
            left = x;
            top = y;
            right = x + request.width as i32;
            bottom = y + height as i32;
            x = match request.anchor.chars().next() {
                Some('m') => (right + left) / 2,
                Some('r') => right,
                _ => left,
            };
            y = match request.anchor.chars().nth(1) {
                Some('m') => (bottom + top) / 2,
                Some('b') => bottom,
                _ => top,
            };
        }

        left = left.max(0);
        top = top.max(0);
        right = right.min(screen_width);
        bottom = bottom.min(screen_height);
        if right <= left || bottom <= top {
            bail!("Text \"{}\" is outside of the display", request.text);
        }

        let mut canvas = self.background_region(&request.background, left, top, (right - left) as u32, (bottom - top) as u32)?;
        let style = TextStyle {
            position: (x as f64, y as f64),
            align: &request.align,
            anchor: &request.anchor,
            color: request.font_color,
        };
        font.draw_text(&mut canvas, (left, top), &request.text, &style)?;
        self.show(&canvas, left, top)
    }

    pub fn display_progress_bar(&mut self, bar: &ProgressBar) -> Result<()> {
        let screen_width = self.width() as i64;
        let screen_height = self.height() as i64;
        let (x, y, width, height) = (bar.x as i64, bar.y as i64, bar.width as i64, bar.height as i64);
        if x > screen_width {
            bail!("Progress bar X coordinate must be <= display width");
        }
        if y > screen_height {
            bail!("Progress bar Y coordinate must be <= display height");
        }
        if x + width > screen_width {
            bail!("Progress bar width exceeds display width");
        }
        if y + height > screen_height {
            bail!("Progress bar height exceeds display height");
        }
        if bar.max_value == bar.min_value {
            bail!("Progress bar max value must differ from min value");
        }
        if bar.width == 0 || bar.height == 0 {
            bail!("Progress bar size must be > 0");
        }

        let value = bar.value.clamp(bar.min_value, bar.max_value);
        let mut image = self.background_region(&bar.background, bar.x, bar.y, bar.width, bar.height)?;

        let fraction = (value - bar.min_value) / (bar.max_value - bar.min_value);
        let horizontal = bar.width > bar.height;
        let extent = if horizontal { bar.width } else { bar.height } as f64;
        if let Some(path) = &bar.bar_image {
            let art = self.open_bar_image(path, bar.width, bar.height)?;
            let filled = (fraction * extent).round() as u32;
            paste_filled_bar(&mut image, &art, filled, bar.bar_image_cap, horizontal, bar.reverse_direction);
            return self.show(&image, bar.x, bar.y);
        }
        let filled = (fraction * extent - 1.0).max(0.0);

        let (mut x1, mut y1, mut x2, mut y2) = (0.0, 0.0, width as f64 - 1.0, height as f64 - 1.0);
        match (horizontal, bar.reverse_direction) {
            (true, true) => x1 = width as f64 - 1.0 - filled,
            (true, false) => x2 = filled,
            (false, true) => y2 = filled,
            (false, false) => y1 = height as f64 - 1.0 - filled,
        }
        raster::fill_rect(&mut image, x1 as i32, y1 as i32, x2 as i32, y2 as i32, bar.bar_color);
        if bar.bar_outline {
            raster::rect_outline(&mut image, 0, 0, bar.width as i32 - 1, bar.height as i32 - 1, bar.bar_color);
        }
        self.show(&image, bar.x, bar.y)
    }

    pub fn display_line_graph(&mut self, graph: &LineGraph) -> Result<()> {
        let screen_width = self.width() as i64;
        let screen_height = self.height() as i64;
        let (x, y, width, height) = (graph.x as i64, graph.y as i64, graph.width as i64, graph.height as i64);
        if x > screen_width {
            bail!("Line graph X coordinate must be <= display width");
        }
        if y > screen_height {
            bail!("Line graph Y coordinate must be <= display height");
        }
        if x + width > screen_width {
            bail!("Line graph width exceeds display width");
        }
        if y + height > screen_height {
            bail!("Line graph height exceeds display height");
        }
        if graph.values.is_empty() {
            bail!("Line graph needs at least one value");
        }

        let mut image = self.background_region(&graph.background, graph.x, graph.y, graph.width, graph.height)?;
        let (mut min_value, mut max_value) = (graph.min_value, graph.max_value);

        if graph.autoscale {
            let mut true_min = max_value;
            let mut true_max = min_value;
            for &value in graph.values.iter().filter(|value| !value.is_nan()) {
                true_min = true_min.min(value);
                true_max = true_max.max(value);
            }
            if true_min != max_value && true_max != min_value {
                min_value = (true_min - 5.0).max(min_value);
                max_value = (true_max + 5.0).min(max_value);
            }
        }

        let step = graph.width as f64 / graph.values.len() as f64;
        let scale_y = if max_value - min_value != 0.0 { graph.height as f64 / (max_value - min_value) } else { 0.0 };
        let points: Vec<(f64, f64)> = graph
            .values
            .iter()
            .filter(|value| !value.is_nan())
            .enumerate()
            .map(|(index, &value)| {
                let value = value.clamp(min_value.min(max_value), max_value.max(min_value));
                (index as f64 * step, graph.height as f64 - (value - min_value) * scale_y)
            })
            .collect();
        raster::polyline(&mut image, &points, graph.line_width, graph.line_color);

        if graph.graph_axis {
            let last_x = graph.width as i32 - 1;
            let last_y = graph.height as i32 - 1;
            raster::line(&mut image, 0, last_y, last_x, last_y, graph.axis_color);
            raster::line(&mut image, 0, 0, 0, last_y, graph.axis_color);
            raster::line(&mut image, 0, 0, 1, 0, graph.axis_color);

            let font = self.open_font(&graph.axis_font, graph.axis_font_size)?;
            let decimals = graph.axis_minmax_decimals;
            let max_text = format!("{max_value:.decimals$}");
            let (_, top, _, _) = font.line_bbox(&max_text, "la")?;
            let style = TextStyle { position: (2.0, -top as f64), align: "left", anchor: "la", color: graph.axis_color };
            font.draw_text(&mut image, (0, 0), &max_text, &style)?;

            let min_text = format!("{min_value:.decimals$}");
            let (_, _, right, bottom) = font.line_bbox(&min_text, "la")?;
            let position = ((last_x - right) as f64, (graph.height as i32 - 2 - bottom) as f64);
            let style = TextStyle { position, align: "left", anchor: "la", color: graph.axis_color };
            font.draw_text(&mut image, (0, 0), &min_text, &style)?;
        }
        self.show(&image, graph.x, graph.y)
    }

    fn draw_radial_decoration(image: &mut RgbImage, angle: f64, radius: f64, width: f64, color: Rgb) {
        let radians = angle.to_radians();
        let center_x = ((radians.cos() * (radius - width / 2.0)) + radius + 0.5).floor();
        let center_y = ((radians.sin() * (radius - width / 2.0)) + radius + 0.5).floor();
        raster::filled_ellipse(
            image,
            (center_x - width / 2.0) as i32,
            (center_y - width / 2.0) as i32,
            (center_x + width / 2.0) as i32,
            (center_y - 1.0 + width / 2.0 - 1.0) as i32,
            color,
        );
    }

    pub fn display_radial_progress_bar(&mut self, bar: &RadialProgressBar) -> Result<()> {
        let (xc, yc, radius) = (bar.xc as i64, bar.yc as i64, bar.radius as i64);
        let mut angle_start = bar.angle_start;
        let mut angle_end = bar.angle_end;
        if angle_start.rem_euclid(361.0) == angle_end.rem_euclid(361.0) {
            if bar.clockwise {
                angle_start += 0.1;
            } else {
                angle_end += 0.1;
            }
        }
        if xc - radius < 0 || xc + radius > self.width() as i64 {
            bail!("Radial is out of screen (left/right)");
        }
        if yc - radius < 0 || yc + radius > self.height() as i64 {
            bail!("Radial is out of screen (up/down)");
        }
        if bar.bar_width == 0 || bar.bar_width > bar.radius {
            bail!("Radial linewidth is {}, must be > 0 and <= radius", bar.bar_width);
        }
        if angle_end.rem_euclid(361.0) == angle_start.rem_euclid(361.0) {
            bail!("Invalid angles values, start = {angle_start}, end = {angle_end}");
        }
        if bar.angle_sep < 0 {
            bail!("Provide an angle_sep value >= 0");
        }
        if bar.angle_steps <= 0 {
            bail!("Provide an angle_step value > 0");
        }
        if bar.angle_sep * bar.angle_steps >= 360 {
            bail!("Given angle_sep and angle_steps values are not correctly set");
        }
        if bar.max_value == bar.min_value {
            bail!("Radial max value must differ from min value");
        }

        let value = bar.value.clamp(bar.min_value, bar.max_value);
        let diameter = 2 * bar.radius;
        let mut image = match &bar.background_image {
            None => solid_image(diameter, diameter, bar.background_color),
            Some(path) => {
                let background = self.open_image(path)?;
                crop_padded(&background, bar.xc - bar.radius as i32, bar.yc - bar.radius as i32, diameter, diameter)
            }
        };

        let pct = (value - bar.min_value) / (bar.max_value - bar.min_value);
        angle_start = angle_start.rem_euclid(361.0);
        angle_end = angle_end.rem_euclid(361.0);

        let radius_f = bar.radius as f64;
        let width_f = bar.bar_width as f64;
        let thickness = bar.bar_width;
        let steps = bar.angle_steps as f64;
        let separated = bar.angle_sep != 0;
        let ellipse_decoration = bar.bar_decoration == "Ellipse";

        if bar.clockwise {
            let span = if angle_end < angle_start { 360.0 - angle_start + angle_end } else { angle_end - angle_start };
            if bar.draw_bar_background {
                raster::arc(&mut image, diameter, angle_start, angle_start + span, thickness, bar.bar_background_color);
            }
            if ellipse_decoration {
                Self::draw_radial_decoration(&mut image, angle_end, radius_f, width_f, bar.bar_background_color);
                Self::draw_radial_decoration(&mut image, angle_start, radius_f, width_f, bar.bar_color);
                Self::draw_radial_decoration(&mut image, angle_start + pct * span, radius_f, width_f, bar.bar_color);
            }
            let filled_end = angle_start + pct * span;
            if !separated {
                raster::arc(&mut image, diameter, angle_start, filled_end, thickness, bar.bar_color);
            } else {
                let segment = span / steps;
                let complete = ((filled_end - angle_start) / segment) as i32;
                for index in 0..complete {
                    let from = angle_start + index as f64 * segment;
                    let to = angle_start + (index + 1) as f64 * segment - bar.angle_sep as f64;
                    raster::arc(&mut image, diameter, from, to, thickness, bar.bar_color);
                }
                raster::arc(&mut image, diameter, angle_start + complete as f64 * segment, filled_end, thickness, bar.bar_color);
            }
        } else {
            let span = if angle_end < angle_start { angle_start - angle_end } else { 360.0 - angle_end + angle_start };
            if bar.draw_bar_background {
                raster::arc(&mut image, diameter, angle_start - span, angle_start, thickness, bar.bar_background_color);
            }
            if ellipse_decoration {
                Self::draw_radial_decoration(&mut image, angle_end, radius_f, width_f, bar.bar_background_color);
                Self::draw_radial_decoration(&mut image, angle_start, radius_f, width_f, bar.bar_color);
                Self::draw_radial_decoration(&mut image, angle_start - pct * span, radius_f, width_f, bar.bar_color);
            }
            let filled_start = angle_start - pct * span;
            if !separated {
                raster::arc(&mut image, diameter, filled_start, angle_start, thickness, bar.bar_color);
            } else {
                let segment = span / steps;
                let complete = ((angle_start - filled_start) / segment) as i32;
                for index in 0..complete {
                    let from = angle_start - (index + 1) as f64 * segment + bar.angle_sep as f64;
                    let to = angle_start - index as f64 * segment;
                    raster::arc(&mut image, diameter, from, to, thickness, bar.bar_color);
                }
                raster::arc(&mut image, diameter, filled_start, angle_start - complete as f64 * segment, thickness, bar.bar_color);
            }
        }

        if bar.with_text {
            let text = bar.text.clone().unwrap_or_else(|| format!("{}%", (pct * 100.0 + 0.5) as i64));
            let font = self.open_font(&bar.font, bar.font_size)?;
            let (left, top, right, bottom) = font.line_bbox(&text, "la")?;
            let text_width = (right - left) as f64;
            let text_height = (bottom - top) as f64;
            let position = (
                radius_f - text_width / 2.0 + bar.text_offset.0 as f64,
                radius_f - top as f64 - text_height / 2.0 + bar.text_offset.1 as f64,
            );
            let style = TextStyle { position, align: "left", anchor: "la", color: bar.font_color };
            font.draw_text(&mut image, (0, 0), &text, &style)?;
        }

        let (box_left, box_top, box_right, box_bottom) = bar.custom_bbox;
        if box_left != 0 || box_top != 0 || box_right != 0 || box_bottom != 0 {
            let cropped_width = (box_right - box_left).max(0) as u32;
            let cropped_height = (box_bottom - box_top).max(0) as u32;
            image = crop_padded(&image, box_left, box_top, cropped_width, cropped_height);
        }
        self.show(&image, bar.xc - bar.radius as i32 + box_left, bar.yc - bar.radius as i32 + box_top)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled_bar(filled: u32, cap: u32, horizontal: bool, reverse: bool) -> Vec<u8> {
        let (width, height) = if horizontal { (10, 1) } else { (1, 10) };
        let art = RgbaImage::from_fn(width, height, |x, y| image::Rgba([(x + y + 1) as u8, 0, 0, 255]));
        let mut image = RgbImage::new(width, height);
        paste_filled_bar(&mut image, &art, filled, cap, horizontal, reverse);
        image.pixels().map(|pixel| pixel.0[0]).collect()
    }

    #[test]
    fn bar_image_is_revealed_and_keeps_its_tip() {
        assert_eq!(filled_bar(0, 2, true, false), [0; 10]);
        assert_eq!(filled_bar(5, 0, true, false), [1, 2, 3, 4, 5, 0, 0, 0, 0, 0]);
        assert_eq!(filled_bar(5, 2, true, false), [1, 2, 3, 9, 10, 0, 0, 0, 0, 0]);
        assert_eq!(filled_bar(10, 2, true, false), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(filled_bar(5, 2, true, true), [0, 0, 0, 0, 0, 1, 2, 8, 9, 10]);
        assert_eq!(filled_bar(5, 2, false, false), [0, 0, 0, 0, 0, 1, 2, 8, 9, 10]);
        assert_eq!(filled_bar(5, 2, false, true), [1, 2, 3, 9, 10, 0, 0, 0, 0, 0]);
    }

    fn roboto(size: u32) -> LoadedFont {
        LoadedFont::load(&tsm_core::paths::fonts_dir().join("roboto/Roboto-Black.ttf"), size).unwrap()
    }

    #[test]
    fn encodes_rgb565_in_both_endiannesses() {
        let mut image = RgbImage::new(5, 1);
        for (index, color) in [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255], [18, 52, 86]].iter().enumerate() {
            image.put_pixel(index as u32, 0, image::Rgb(*color));
        }
        assert_eq!(image_to_rgb565(&image, false), [0, 248, 224, 7, 31, 0, 255, 255, 170, 17]);
        assert_eq!(image_to_rgb565(&image, true), [248, 0, 7, 224, 0, 31, 255, 255, 17, 170]);
    }

    #[test]
    fn matches_pillow_text_lengths() {
        assert_eq!(roboto(17).text_length("Hello"), 41);
        assert_eq!(roboto(17).text_length("jpg"), 25);
        assert_eq!(roboto(22).text_length("x"), 11);
        assert_eq!(roboto(10).text_length("Hello"), 24);
    }

    #[test]
    fn matches_pillow_anchor_boxes() {
        let font = roboto(17);
        assert_eq!(font.line_bbox("Hello", "la").unwrap(), (0, 3, 41, 16));
        assert_eq!(font.line_bbox("Hello", "mm").unwrap(), (-21, -7, 20, 6));
        assert_eq!(font.line_bbox("jpg", "la").unwrap().3, 19);
    }
}
