// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use image::RgbImage;
use tsm_core::paths::{fonts_dir, themes_dir};
use tsm_lcd::drivers::simulated::Simulated;
use tsm_lcd::{Lcd, LineGraph, ProgressBar, RadialProgressBar, Text, TextBackground};

fn output_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/agent-lcd1/render-check");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn background() -> PathBuf {
    themes_dir().join("3.5inchTheme2/background.png")
}

fn lcd_with_background(name: &str) -> (Lcd, PathBuf) {
    let output = output_dir().join(format!("rs_{name}.png"));
    let simulated = Simulated::with_output((320, 480), output.clone()).unwrap();
    let mut lcd = Lcd::new(Box::new(simulated));
    lcd.display_bitmap(&background(), 0, 0, 0, 0).unwrap();
    (lcd, output)
}

fn saved(path: &Path) -> RgbImage {
    image::open(path).unwrap().to_rgb8()
}

fn font(relative: &str) -> PathBuf {
    fonts_dir().join(relative)
}

#[test]
fn renders_text_variants() {
    let (mut lcd, output) = lcd_with_background("text");
    lcd.display_text(&Text {
        text: "Hello 50%".into(),
        x: 20,
        y: 30,
        font: font("roboto/Roboto-Black.ttf"),
        font_size: 24,
        font_color: (255, 255, 255),
        background: TextBackground::Image(background()),
        anchor: "lt".into(),
        ..Default::default()
    })
    .unwrap();
    lcd.display_text(&Text {
        text: "CPU\nLoad 45%".into(),
        x: 100,
        y: 100,
        width: 120,
        height: 50,
        font: font("roboto/Roboto-Black.ttf"),
        font_size: 18,
        font_color: (255, 200, 0),
        background: TextBackground::Image(background()),
        align: "center".into(),
        anchor: "mm".into(),
    })
    .unwrap();
    lcd.display_text(&Text {
        text: "Solid bg".into(),
        x: 20,
        y: 180,
        font: font("roboto-mono/RobotoMono-Regular.ttf"),
        font_size: 20,
        font_color: (0, 0, 0),
        background: TextBackground::Color((200, 220, 255)),
        ..Default::default()
    })
    .unwrap();
    lcd.display_text(&Text {
        text: "1".into(),
        x: 20,
        y: 180,
        font: font("roboto-mono/RobotoMono-Regular.ttf"),
        font_size: 20,
        font_color: (0, 0, 0),
        background: TextBackground::Color((200, 220, 255)),
        ..Default::default()
    })
    .unwrap();
    let image = saved(&output);
    assert_eq!(image.get_pixel(112, 200).0, [200, 220, 255]);
    assert!((20..40).any(|x| image.get_pixel(x, 40).0 == [255, 255, 255]));
}

#[test]
fn renders_progress_bar() {
    let (mut lcd, output) = lcd_with_background("progress");
    lcd.display_progress_bar(&ProgressBar {
        x: 20,
        y: 200,
        width: 200,
        height: 20,
        value: 63.0,
        bar_color: (0, 200, 100),
        background: TextBackground::Image(background()),
        ..Default::default()
    })
    .unwrap();
    lcd.display_progress_bar(&ProgressBar {
        x: 20,
        y: 240,
        width: 20,
        height: 120,
        value: 30.0,
        bar_color: (255, 80, 0),
        bar_outline: false,
        reverse_direction: true,
        background: TextBackground::Color((10, 10, 10)),
        ..Default::default()
    })
    .unwrap();
    let image = saved(&output);
    assert_eq!(image.get_pixel(100, 210).0, [0, 200, 100]);
    assert_ne!(image.get_pixel(200, 210).0, [0, 200, 100]);
}

#[test]
fn renders_line_graph() {
    let (mut lcd, output) = lcd_with_background("graph");
    let values: Vec<f64> = (0..30).map(|index| 50.0 + 40.0 * (index as f64 / 4.0).sin()).collect();
    lcd.display_line_graph(&LineGraph {
        x: 20,
        y: 240,
        width: 200,
        height: 80,
        values,
        line_color: (0, 255, 255),
        line_width: 2,
        axis_color: (255, 255, 255),
        background: TextBackground::Image(background()),
        ..Default::default()
    })
    .unwrap();
    let image = saved(&output);
    assert!((240..320).any(|y| (20..220).any(|x| image.get_pixel(x, y).0 == [0, 255, 255])));
}

#[test]
fn renders_radial_progress_bars() {
    let (mut lcd, output) = lcd_with_background("radial");
    lcd.display_radial_progress_bar(&RadialProgressBar {
        xc: 80,
        yc: 380,
        radius: 60,
        bar_width: 12,
        value: 70.0,
        angle_start: 135.0,
        angle_end: 45.0,
        font: font("roboto/Roboto-Black.ttf"),
        font_size: 24,
        font_color: (255, 255, 255),
        bar_color: (0, 200, 100),
        bar_background_color: (60, 60, 60),
        draw_bar_background: true,
        background_image: Some(background()),
        ..Default::default()
    })
    .unwrap();
    lcd.display_radial_progress_bar(&RadialProgressBar {
        xc: 240,
        yc: 380,
        radius: 60,
        bar_width: 12,
        value: 40.0,
        angle_start: 135.0,
        angle_end: 45.0,
        angle_sep: 0,
        clockwise: false,
        font: font("roboto/Roboto-Black.ttf"),
        font_size: 20,
        font_color: (255, 255, 255),
        bar_color: (255, 120, 0),
        bar_background_color: (60, 60, 60),
        draw_bar_background: true,
        bar_decoration: "Ellipse".into(),
        background_image: Some(background()),
        ..Default::default()
    })
    .unwrap();
    let image = saved(&output);
    assert!((20..140).any(|x| (320..440).any(|y| image.get_pixel(x, y).0 == [0, 200, 100])));
}
