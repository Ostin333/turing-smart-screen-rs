// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread::sleep;
use std::time::Duration;

use anyhow::{bail, Result};
use image::{imageops, RgbImage};
use serialport::SerialPortInfo;
use tsm_core::{Orientation, Rgb};

use crate::comm::LcdComm;
use crate::lcd::image_to_rgb565;
use crate::serial_link::{find_port, SerialLink};

const BAUD_RATE: u32 = 115_200;
const BITMAP_COOLDOWN: Duration = Duration::from_millis(50);
const DEFAULT_BRIGHTNESS: u8 = 25;
const HELLO_PAYLOAD: [u8; 5] = *b"HELLO";
const PACKET_LENGTH: usize = 10;
const PAYLOAD_LENGTH: usize = 8;

#[derive(Clone, Copy)]
#[repr(u8)]
enum Command {
    Hello = 0xCA,
    SetOrientation = 0xCB,
    DisplayBitmap = 0xCC,
    SetLighting = 0xCD,
    SetBrightness = 0xCE,
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum OrientationValue {
    Portrait = 0,
    Landscape = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubRevision {
    A01,
    A02,
    A11,
    A12,
}

fn detect_port(ports: &[SerialPortInfo]) -> Option<String> {
    find_port(ports, |info| {
        info.serial_number.as_deref() == Some("2017-2-25") || (info.vid == 0x1a86 && info.pid == 0x5722)
    })
}

fn command_packet(command: u8, payload: &[u8]) -> [u8; PACKET_LENGTH] {
    let mut packet = [0u8; PACKET_LENGTH];
    packet[0] = command;
    for (slot, byte) in packet[1..=PAYLOAD_LENGTH].iter_mut().zip(payload) {
        *slot = *byte;
    }
    packet[PACKET_LENGTH - 1] = command;
    packet
}

fn bitmap_payload(x0: i32, y0: i32, x1: i32, y1: i32) -> [u8; PAYLOAD_LENGTH] {
    let high_low = |value: i32| [((value >> 8) & 255) as u8, (value & 255) as u8];
    let [x0_high, x0_low] = high_low(x0);
    let [y0_high, y0_low] = high_low(y0);
    let [x1_high, x1_low] = high_low(x1);
    let [y1_high, y1_low] = high_low(y1);
    [x0_high, x0_low, y0_high, y0_low, x1_high, x1_low, y1_high, y1_low]
}

pub struct RevB {
    link: SerialLink,
    orientation: Orientation,
    display_width: u32,
    display_height: u32,
    sub_revision: SubRevision,
}

impl RevB {
    pub fn new(com_port: &str, display_size: (u32, u32)) -> Result<Self> {
        tracing::debug!("HW revision: B");
        let mut link = SerialLink::new(com_port, detect_port, BAUD_RATE);
        link.open()?;
        Ok(Self {
            link,
            orientation: Orientation::Portrait,
            display_width: display_size.0,
            display_height: display_size.1,
            sub_revision: SubRevision::A01,
        })
    }

    pub fn sub_revision(&self) -> SubRevision {
        self.sub_revision
    }

    fn is_flagship(&self) -> bool {
        matches!(self.sub_revision, SubRevision::A02 | SubRevision::A12)
    }

    fn is_brightness_range(&self) -> bool {
        matches!(self.sub_revision, SubRevision::A11 | SubRevision::A12)
    }

    fn is_reversed(&self) -> bool {
        matches!(self.orientation, Orientation::ReversePortrait | Orientation::ReverseLandscape)
    }

    fn send_command(&mut self, command: Command, payload: &[u8]) -> Result<()> {
        self.link.write(&command_packet(command as u8, payload))
    }

    fn hello(&mut self) -> Result<()> {
        self.send_command(Command::Hello, &HELLO_PAYLOAD)?;
        let response = self.link.read(PACKET_LENGTH)?;
        self.link.flush_input();

        if response.len() != PACKET_LENGTH {
            tracing::warn!("Device not recognised (short response to HELLO)");
        }
        if response.is_empty() {
            bail!("Device did not return anything");
        }
        if response[0] != Command::Hello as u8 || response[response.len() - 1] != Command::Hello as u8 {
            tracing::warn!("Device not recognised (bad framing)");
        }
        if response.get(1..6) != Some(&HELLO_PAYLOAD[..]) {
            tracing::warn!("Device not recognised (No HELLO; got {:?})", response.get(1..6));
        }
        if response.len() < 8 {
            bail!("Device returned a truncated answer to HELLO");
        }
        if response[6] == 0xA {
            match response[7] {
                0x01 => self.sub_revision = SubRevision::A01,
                0x02 => self.sub_revision = SubRevision::A02,
                0x11 => self.sub_revision = SubRevision::A11,
                0x12 => self.sub_revision = SubRevision::A12,
                _ => tracing::warn!("Display returned unknown sub-revision on Hello answer"),
            }
        }
        tracing::debug!("HW sub-revision: {:?}", self.sub_revision);
        Ok(())
    }

    fn serialize_image(&self, image: &RgbImage, width: u32, height: u32) -> Vec<u8> {
        let mut image = if image.width() != width || image.height() != height {
            imageops::crop_imm(image, 0, 0, width, height).to_image()
        } else {
            image.clone()
        };
        if self.is_reversed() {
            image = imageops::rotate180(&image);
        }
        image_to_rgb565(&image, true)
    }
}

impl LcdComm for RevB {
    fn native_size(&self) -> (u32, u32) {
        (self.display_width, self.display_height)
    }

    fn orientation(&self) -> Orientation {
        self.orientation
    }

    fn initialize_comm(&mut self) -> Result<()> {
        self.hello()
    }

    fn reset(&mut self) -> Result<()> {
        self.clear()
    }

    fn clear(&mut self) -> Result<()> {
        let backup_orientation = self.orientation;
        self.set_orientation(Orientation::Portrait)?;
        let (width, height) = self.size();
        let blank = RgbImage::from_pixel(width, height, image::Rgb([255, 255, 255]));
        self.display_image(&blank, 0, 0)?;
        self.set_orientation(backup_orientation)
    }

    fn screen_off(&mut self) -> Result<()> {
        self.set_brightness(0)
    }

    fn screen_on(&mut self) -> Result<()> {
        self.set_brightness(DEFAULT_BRIGHTNESS)
    }

    fn set_brightness(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            bail!("Brightness level must be [0-100]");
        }
        let converted_level = if self.is_brightness_range() {
            ((level as f64 / 100.0) * 255.0) as u8
        } else {
            tracing::info!("Your display does not support custom brightness level");
            if level == 0 { 1 } else { 0 }
        };
        self.send_command(Command::SetBrightness, &[converted_level])
    }

    fn set_backplate_led_color(&mut self, color: Rgb) -> Result<()> {
        if self.is_flagship() {
            self.send_command(Command::SetLighting, &[color.0, color.1, color.2])
        } else {
            tracing::info!("Only HW revision 'flagship' supports backplate LED color setting");
            Ok(())
        }
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.orientation = orientation;
        let value = if orientation.is_landscape() { OrientationValue::Landscape } else { OrientationValue::Portrait };
        self.send_command(Command::SetOrientation, &[value as u8])
    }

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()> {
        let (width, height) = self.size();
        let image_width = image.width().min(width);
        let image_height = image.height().min(height);
        if x > width {
            bail!("Image X coordinate must be <= display width");
        }
        if y > height {
            bail!("Image Y coordinate must be <= display height");
        }
        if image_height == 0 {
            bail!("Image height must be > 0");
        }
        if image_width == 0 {
            bail!("Image width must be > 0");
        }

        let (x, y, width_i, height_i) = (x as i32, y as i32, width as i32, height as i32);
        let (iw, ih) = (image_width as i32, image_height as i32);
        let (x0, y0, x1, y1) = if self.is_reversed() {
            (width_i - x - iw, height_i - y - ih, width_i - x - 1, height_i - y - 1)
        } else {
            (x, y, x + iw - 1, y + ih - 1)
        };
        self.send_command(Command::DisplayBitmap, &bitmap_payload(x0, y0, x1, y1))?;

        let rgb565 = self.serialize_image(image, image_width, image_height);
        for chunk in rgb565.chunks(width as usize * 8) {
            self.link.write(chunk)?;
        }
        sleep(BITMAP_COOLDOWN);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_hello_command() {
        assert_eq!(command_packet(Command::Hello as u8, &HELLO_PAYLOAD), [202, 72, 69, 76, 76, 79, 0, 0, 0, 202]);
    }

    #[test]
    fn frames_bitmap_command() {
        assert_eq!(
            command_packet(Command::DisplayBitmap as u8, &bitmap_payload(10, 300, 329, 479)),
            [204, 0, 10, 1, 44, 1, 73, 1, 223, 204]
        );
        assert_eq!(
            command_packet(Command::DisplayBitmap as u8, &bitmap_payload(210, 130, 309, 179)),
            [204, 0, 210, 0, 130, 1, 53, 0, 179, 204]
        );
    }

    #[test]
    fn frames_lighting_and_brightness_commands() {
        assert_eq!(command_packet(Command::SetLighting as u8, &[1, 2, 3]), [205, 1, 2, 3, 0, 0, 0, 0, 0, 205]);
        assert_eq!(command_packet(Command::SetBrightness as u8, &[63]), [206, 63, 0, 0, 0, 0, 0, 0, 0, 206]);
        assert_eq!(
            command_packet(Command::SetOrientation as u8, &[OrientationValue::Landscape as u8]),
            [203, 1, 0, 0, 0, 0, 0, 0, 0, 203]
        );
    }
}
