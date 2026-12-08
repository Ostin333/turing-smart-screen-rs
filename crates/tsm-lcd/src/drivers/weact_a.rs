// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::{ensure, Result};
use image::RgbImage;
use serialport::SerialPortInfo;
use tsm_core::Orientation;

use crate::comm::LcdComm;
use crate::serial_link::{find_port, SerialLink};

pub const CMD_SET_ORIENTATION: u8 = 0x02;
pub const CMD_SET_BRIGHTNESS: u8 = 0x03;
pub const CMD_FULL: u8 = 0x04;
pub const CMD_SET_BITMAP: u8 = 0x05;
pub const CMD_ENABLE_HUMITURE_REPORT: u8 = 0x06;
pub const CMD_FREE: u8 = 0x07;
pub const CMD_SYSTEM_VERSION: u8 = 0x42;
pub const CMD_END: u8 = 0x0a;
pub const CMD_READ: u8 = 0x80;

pub const BAUD_RATE: u32 = 115_200;
const VERSION_RESPONSE_SIZE: usize = 19;
const BRIGHTNESS_TRANSITION_MS: u16 = 1000;

pub fn bitmap_command(xs: u16, ys: u16, xe: u16, ye: u16) -> [u8; 10] {
    let [xs_low, xs_high] = xs.to_le_bytes();
    let [ys_low, ys_high] = ys.to_le_bytes();
    let [xe_low, xe_high] = xe.to_le_bytes();
    let [ye_low, ye_high] = ye.to_le_bytes();
    [CMD_SET_BITMAP, xs_low, xs_high, ys_low, ys_high, xe_low, xe_high, ye_low, ye_high, CMD_END]
}

pub fn full_command(width: u32, height: u32, color: (u8, u8, u8)) -> [u8; 12] {
    let red = u16::from(color.0 >> 3);
    let green = u16::from(color.1 >> 2);
    let blue = u16::from(color.2 >> 3);
    let [low, high] = ((red << 11) | (green << 5) | blue).to_le_bytes();
    [
        CMD_FULL,
        0,
        0,
        0,
        0,
        (width.wrapping_sub(1) & 0xff) as u8,
        ((width >> 8) & 0xff) as u8,
        (height.wrapping_sub(1) & 0xff) as u8,
        ((height >> 8) & 0xff) as u8,
        low,
        high,
        CMD_END,
    ]
}

pub fn brightness_command(level: u8) -> Result<[u8; 5]> {
    ensure!(level <= 100, "Brightness level must be [0-100]");
    let converted = ((f64::from(level) / 100.0) * 255.0) as u8;
    let [low, high] = BRIGHTNESS_TRANSITION_MS.to_le_bytes();
    Ok([CMD_SET_BRIGHTNESS, converted, low, high, CMD_END])
}

pub fn orientation_command(orientation: Orientation) -> [u8; 3] {
    [CMD_SET_ORIENTATION, orientation as u8, CMD_END]
}

pub fn free_command() -> [u8; 2] {
    [CMD_FREE, CMD_END]
}

pub fn version_request() -> [u8; 2] {
    [CMD_SYSTEM_VERSION | CMD_READ, CMD_END]
}

pub fn sensor_report_command(time_ms: u32) -> Option<[u8; 4]> {
    if time_ms > 0xffff || (time_ms < 500 && time_ms != 0) {
        return None;
    }
    let [low, high] = (time_ms as u16).to_le_bytes();
    Some([CMD_ENABLE_HUMITURE_REPORT, low, high, CMD_END])
}

pub fn image_to_rgb565_le(image: &RgbImage) -> Vec<u8> {
    let mut data = Vec::with_capacity(image.as_raw().len() / 3 * 2);
    for pixel in image.pixels() {
        let red = u16::from(pixel[0] >> 3);
        let green = u16::from(pixel[1] >> 2);
        let blue = u16::from(pixel[2] >> 3);
        data.extend_from_slice(&((red << 11) | (green << 5) | blue).to_le_bytes());
    }
    data
}

pub struct BitmapRequest {
    pub header: [u8; 10],
    pub chunk_size: usize,
}

pub fn bitmap_request(
    image: &RgbImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<BitmapRequest> {
    let image_width = image.width().min(width);
    let image_height = image.height().min(height);
    ensure!(x <= width, "Display Image X {x} coordinate must be <= display width {width}");
    ensure!(y <= height, "Display Image Y {y} coordinate must be <= display height {height}");
    ensure!(image_height > 0, "Image height must be > 0");
    ensure!(image_width > 0, "Image width must be > 0");
    ensure!(x + image_width <= width, "Display Bitmap width+x exceeds display width {width}");
    ensure!(y + image_height <= height, "Display Bitmap height+y exceeds display height {height}");
    Ok(BitmapRequest {
        header: bitmap_command(
            u16::try_from(x)?,
            u16::try_from(y)?,
            u16::try_from(x + image_width - 1)?,
            u16::try_from(y + image_height - 1)?,
        ),
        chunk_size: width as usize * 4,
    })
}

pub fn send_bitmap(link: &mut SerialLink, request: &BitmapRequest, rgb565: &[u8]) -> Result<()> {
    link.write(&request.header)?;
    for chunk in rgb565.chunks(request.chunk_size) {
        link.write(chunk)?;
    }
    Ok(())
}

pub fn is_weact_a_port(info: &serialport::UsbPortInfo) -> bool {
    (info.vid == 0x1a86 && info.pid == 0xfe0c)
        || info.serial_number.as_deref().is_some_and(|serial| serial.starts_with("AB"))
}

fn detect_port(ports: &[SerialPortInfo]) -> Option<String> {
    find_port(ports, is_weact_a_port)
}

pub struct WeActA {
    link: SerialLink,
    display_size: (u32, u32),
    orientation: Orientation,
    brightness: u8,
    temperature: f32,
    humidity: f32,
}

impl WeActA {
    pub fn new(com_port: &str, display_size: (u32, u32)) -> Result<Self> {
        let mut link = SerialLink::new(com_port, detect_port, BAUD_RATE);
        link.open()?;
        Ok(Self {
            link,
            display_size,
            orientation: Orientation::Portrait,
            brightness: 0,
            temperature: 0.0,
            humidity: 0.0,
        })
    }

    pub fn full(&mut self, color: (u8, u8, u8)) -> Result<()> {
        let (width, height) = self.size();
        self.link.write(&full_command(width, height, color))
    }

    pub fn set_sensor_report_time(&mut self, time_ms: u32) -> Result<bool> {
        match sensor_report_command(time_ms) {
            Some(command) => {
                self.link.write(&command)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    pub fn free(&mut self) -> Result<()> {
        self.link.write(&free_command())
    }

    pub fn handle_sensor_report(&mut self) -> Result<(f32, f32)> {
        let available = self.link.read_available()?;
        if available.first() == Some(&(CMD_ENABLE_HUMITURE_REPORT | CMD_READ)) {
            let mut data = available[1..].to_vec();
            if data.len() < 5 {
                data.extend(self.link.read(5 - data.len())?);
            }
            if data.len() >= 5 && data[4] == CMD_END {
                self.temperature = f32::from(u16::from_le_bytes([data[0], data[1]])) / 100.0;
                self.humidity = f32::from(i16::from_le_bytes([data[2], data[3]])) / 100.0;
            }
        }
        Ok((self.temperature, self.humidity))
    }
}

impl LcdComm for WeActA {
    fn native_size(&self) -> (u32, u32) {
        self.display_size
    }

    fn orientation(&self) -> Orientation {
        self.orientation
    }

    fn initialize_comm(&mut self) -> Result<()> {
        self.link.read_available()?;
        self.link.write(&version_request())?;
        let response = self.link.read(VERSION_RESPONSE_SIZE)?;
        self.link.flush_input();
        if response.len() == VERSION_RESPONSE_SIZE {
            let version = String::from_utf8_lossy(&response[1..9]);
            tracing::info!("Device version: {}", version.trim());
        } else {
            tracing::info!("Get version failed");
        }
        Ok(())
    }

    fn reset(&mut self) -> Result<()> {
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        self.full((0, 0, 0))
    }

    fn screen_off(&mut self) -> Result<()> {
        self.set_brightness(0)?;
        self.set_sensor_report_time(0)?;
        self.free()
    }

    fn screen_on(&mut self) -> Result<()> {
        self.set_brightness(self.brightness)
    }

    fn set_brightness(&mut self, level: u8) -> Result<()> {
        self.link.write(&brightness_command(level)?)?;
        self.brightness = level;
        Ok(())
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.orientation = orientation;
        self.link.write(&orientation_command(orientation))
    }

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()> {
        let (width, height) = self.size();
        let request = bitmap_request(image, x, y, width, height)?;
        send_bitmap(&mut self.link, &request, &image_to_rgb565_le(image))
    }
}
