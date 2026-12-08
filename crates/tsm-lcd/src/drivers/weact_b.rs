// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::Result;
use image::RgbImage;
use serialport::{SerialPortInfo, UsbPortInfo};
use tsm_core::Orientation;

use super::weact_a::{
    bitmap_request, brightness_command, free_command, full_command, image_to_rgb565_le, orientation_command,
    send_bitmap, version_request, BAUD_RATE,
};
use crate::comm::LcdComm;
use crate::serial_link::{find_port, SerialLink};

const VERSION_RESPONSE_SIZE: usize = 19;

pub fn is_weact_b_port(info: &UsbPortInfo) -> bool {
    (info.vid == 0x1a86 && info.pid == 0xfe0c)
        || info.serial_number.as_deref().is_some_and(|serial| serial.starts_with("AD"))
}

fn detect_port(ports: &[SerialPortInfo]) -> Option<String> {
    find_port(ports, is_weact_b_port)
}

pub struct WeActB {
    link: SerialLink,
    display_size: (u32, u32),
    orientation: Orientation,
    brightness: u8,
}

impl WeActB {
    pub fn new(com_port: &str, display_size: (u32, u32)) -> Result<Self> {
        let mut link = SerialLink::new(com_port, detect_port, BAUD_RATE);
        link.open()?;
        Ok(Self { link, display_size, orientation: Orientation::Portrait, brightness: 0 })
    }

    pub fn full(&mut self, color: (u8, u8, u8)) -> Result<()> {
        let (width, height) = self.size();
        self.link.write(&full_command(width, height, color))
    }

    pub fn free(&mut self) -> Result<()> {
        self.link.write(&free_command())
    }
}

impl LcdComm for WeActB {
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
