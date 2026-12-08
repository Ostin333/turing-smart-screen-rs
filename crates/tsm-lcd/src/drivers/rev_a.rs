// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread::sleep;
use std::time::Duration;

use anyhow::{bail, Result};
use image::{imageops, RgbImage};
use serialport::SerialPortInfo;
use tsm_core::Orientation;

use crate::comm::LcdComm;
use crate::lcd::image_to_rgb565;
use crate::serial_link::{find_port, SerialLink};

const BAUD_RATE: u32 = 115_200;
const RESET_REOPEN_DELAY: Duration = Duration::from_secs(5);
const ORIENTATION_PACKET_LENGTH: usize = 16;

#[derive(Clone, Copy)]
#[repr(u8)]
enum Command {
    Reset = 101,
    Clear = 102,
    ScreenOff = 108,
    ScreenOn = 109,
    SetBrightness = 110,
    SetOrientation = 121,
    DisplayBitmap = 197,
    Hello = 69,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubRevision {
    Turing35,
    UsbMonitor35,
    UsbMonitor5,
    UsbMonitor7,
}

impl SubRevision {
    fn from_hello_response(response: &[u8]) -> Self {
        match response {
            [1, 1, 1, 1, 1, 1] => Self::UsbMonitor35,
            [2, 2, 2, 2, 2, 2] => Self::UsbMonitor5,
            [3, 3, 3, 3, 3, 3] => Self::UsbMonitor7,
            _ => Self::Turing35,
        }
    }

    fn display_size(self) -> (u32, u32) {
        match self {
            Self::Turing35 | Self::UsbMonitor35 => (320, 480),
            Self::UsbMonitor5 => (480, 800),
            Self::UsbMonitor7 => (600, 1024),
        }
    }
}

fn detect_port(ports: &[SerialPortInfo]) -> Option<String> {
    find_port(ports, |info| {
        info.serial_number.as_deref() == Some("USB35INCHIPSV2") || (info.vid == 0x1a86 && info.pid == 0x5722)
    })
}

fn command_packet(command: u8, x: u32, y: u32, ex: u32, ey: u32) -> [u8; 6] {
    [
        (x >> 2) as u8,
        (((x & 3) << 6) + (y >> 4)) as u8,
        (((y & 15) << 4) + (ex >> 6)) as u8,
        (((ex & 63) << 2) + (ey >> 8)) as u8,
        (ey & 255) as u8,
        command,
    ]
}

fn orientation_packet(orientation: Orientation, width: u32, height: u32) -> [u8; ORIENTATION_PACKET_LENGTH] {
    let mut packet = [0u8; ORIENTATION_PACKET_LENGTH];
    packet[..6].copy_from_slice(&command_packet(Command::SetOrientation as u8, 0, 0, 0, 0));
    packet[6] = orientation as u8 + 100;
    packet[7] = (width >> 8) as u8;
    packet[8] = (width & 255) as u8;
    packet[9] = (height >> 8) as u8;
    packet[10] = (height & 255) as u8;
    packet
}

pub struct RevA {
    link: SerialLink,
    orientation: Orientation,
    display_width: u32,
    display_height: u32,
    sub_revision: SubRevision,
}

impl RevA {
    pub fn new(com_port: &str, display_size: (u32, u32)) -> Result<Self> {
        tracing::debug!("HW revision: A");
        let mut link = SerialLink::new(com_port, detect_port, BAUD_RATE);
        link.open()?;
        Ok(Self {
            link,
            orientation: Orientation::Portrait,
            display_width: display_size.0,
            display_height: display_size.1,
            sub_revision: SubRevision::Turing35,
        })
    }

    pub fn sub_revision(&self) -> SubRevision {
        self.sub_revision
    }

    fn send_command(&mut self, command: Command, x: u32, y: u32, ex: u32, ey: u32) -> Result<()> {
        self.link.write(&command_packet(command as u8, x, y, ex, ey))
    }

    fn hello(&mut self) -> Result<()> {
        self.link.write(&[Command::Hello as u8; 6])?;
        let response = self.link.read(6)?;
        self.link.flush_input();
        self.sub_revision = SubRevision::from_hello_response(&response);
        (self.display_width, self.display_height) = self.sub_revision.display_size();
        tracing::debug!("HW sub-revision: {:?}", self.sub_revision);
        Ok(())
    }
}

impl LcdComm for RevA {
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
        tracing::info!("Display reset (COM port may change)...");
        self.send_command(Command::Reset, 0, 0, 0, 0)?;
        self.link.close();
        sleep(RESET_REOPEN_DELAY);
        self.link.open()
    }

    fn clear(&mut self) -> Result<()> {
        self.set_orientation(Orientation::Portrait)?;
        self.send_command(Command::Clear, 0, 0, 0, 0)?;
        self.set_orientation(Orientation::Portrait)
    }

    fn screen_off(&mut self) -> Result<()> {
        self.send_command(Command::ScreenOff, 0, 0, 0, 0)
    }

    fn screen_on(&mut self) -> Result<()> {
        self.send_command(Command::ScreenOn, 0, 0, 0, 0)
    }

    fn set_brightness(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            bail!("Brightness level must be [0-100]");
        }
        let absolute_level = (255.0 - (level as f64 / 100.0) * 255.0) as u32;
        self.send_command(Command::SetBrightness, absolute_level, 0, 0, 0)
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.orientation = orientation;
        let (width, height) = self.size();
        self.link.write(&orientation_packet(orientation, width, height))
    }

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()> {
        let (width, height) = self.size();
        let mut image_width = image.width();
        let mut image_height = image.height();
        if x + image_width > width {
            image_width = width.saturating_sub(x);
        }
        if y + image_height > height {
            image_height = height.saturating_sub(y);
        }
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
        let visible;
        let image = if image_width != image.width() || image_height != image.height() {
            visible = imageops::crop_imm(image, 0, 0, image_width, image_height).to_image();
            &visible
        } else {
            image
        };

        self.send_command(Command::DisplayBitmap, x, y, x + image_width - 1, y + image_height - 1)?;
        let rgb565 = image_to_rgb565(image, false);
        for chunk in rgb565.chunks(width as usize * 8) {
            self.link.write(chunk)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_bitmap_command() {
        assert_eq!(command_packet(Command::DisplayBitmap as u8, 10, 300, 329, 479), [2, 146, 197, 37, 223, 197]);
    }

    #[test]
    fn packs_brightness_and_clear_commands() {
        assert_eq!(command_packet(Command::SetBrightness as u8, 192, 0, 0, 0), [48, 0, 0, 0, 0, 110]);
        assert_eq!(command_packet(Command::SetBrightness as u8, 191, 0, 0, 0), [47, 192, 0, 0, 0, 110]);
        assert_eq!(command_packet(Command::Clear as u8, 0, 0, 0, 0), [0, 0, 0, 0, 0, 102]);
    }

    #[test]
    fn packs_orientation_packets() {
        assert_eq!(
            orientation_packet(Orientation::Landscape, 480, 320),
            [0, 0, 0, 0, 0, 121, 102, 1, 224, 1, 64, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            orientation_packet(Orientation::ReversePortrait, 320, 480),
            [0, 0, 0, 0, 0, 121, 101, 1, 64, 1, 224, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn maps_hello_responses_to_sub_revisions() {
        assert_eq!(SubRevision::from_hello_response(&[1; 6]), SubRevision::UsbMonitor35);
        assert_eq!(SubRevision::from_hello_response(&[2; 6]), SubRevision::UsbMonitor5);
        assert_eq!(SubRevision::from_hello_response(&[3; 6]), SubRevision::UsbMonitor7);
        assert_eq!(SubRevision::from_hello_response(&[]), SubRevision::Turing35);
        assert_eq!(SubRevision::UsbMonitor7.display_size(), (600, 1024));
        assert_eq!(SubRevision::UsbMonitor5.display_size(), (480, 800));
        assert_eq!(SubRevision::Turing35.display_size(), (320, 480));
    }

    #[test]
    fn hello_command_is_six_command_bytes() {
        assert_eq!([Command::Hello as u8; 6], [69; 6]);
    }
}
