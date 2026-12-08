// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::{bail, Result};
use image::{imageops, RgbImage};
use serialport::SerialPortInfo;
use tsm_core::Orientation;

use crate::comm::LcdComm;
use crate::lcd::image_to_rgb565;
use crate::serial_link::{find_port, SerialLink};

const BAUD_RATE: u32 = 115_200;
const DEFAULT_BRIGHTNESS: u8 = 25;
const BITMAP_CHUNK_SIZE: usize = 63;
const BITMAP_CHUNK_PREFIX: u8 = 0x50;
const WHITE_RGB565: u16 = 0xFFFF;

#[derive(Clone, Copy)]
enum Command {
    SetOriginal,
    Set180,
    SetBrightness,
    DisplayColor,
    BlockWrite,
    IntoPictureMode,
    OutOfPictureMode,
}

impl Command {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::SetOriginal => &[67, 72, 0, 0],
            Self::Set180 => &[67, 71, 0, 0],
            Self::SetBrightness => &[67, 67],
            Self::DisplayColor => &[67, 66],
            Self::BlockWrite => &[67, 65],
            Self::IntoPictureMode => &[68, 0, 0, 0],
            Self::OutOfPictureMode => &[65, 0, 0, 0],
        }
    }
}

fn detect_port(ports: &[SerialPortInfo]) -> Option<String> {
    find_port(ports, |info| info.vid == 0x454d && info.pid == 0x4e41)
}

fn command_message(command: Command, payload: &[u8]) -> Vec<u8> {
    let mut message = command.bytes().to_vec();
    message.extend_from_slice(payload);
    message
}

fn block_write_payload(x0: u32, x1: u32, y0: u32, y1: u32) -> Vec<u8> {
    [x0, x1, y0, y1]
        .iter()
        .flat_map(|value| (*value as u16).to_be_bytes())
        .collect()
}

pub struct RevD {
    link: SerialLink,
    orientation: Orientation,
    display_width: u32,
    display_height: u32,
}

impl RevD {
    pub fn new(com_port: &str, display_size: (u32, u32)) -> Result<Self> {
        tracing::debug!("HW revision: D");
        let mut link = SerialLink::new(com_port, detect_port, BAUD_RATE);
        link.open()?;
        Ok(Self {
            link,
            orientation: Orientation::Portrait,
            display_width: display_size.0,
            display_height: display_size.1,
        })
    }

    fn send_command(&mut self, command: Command, payload: &[u8]) -> Result<()> {
        self.link.write(&command_message(command, payload))?;
        self.link.flush_input();
        Ok(())
    }
}

impl LcdComm for RevD {
    fn native_size(&self) -> (u32, u32) {
        (self.display_width, self.display_height)
    }

    fn orientation(&self) -> Orientation {
        self.orientation
    }

    fn initialize_comm(&mut self) -> Result<()> {
        Ok(())
    }

    fn reset(&mut self) -> Result<()> {
        self.clear()
    }

    fn clear(&mut self) -> Result<()> {
        self.send_command(Command::DisplayColor, &WHITE_RGB565.to_be_bytes())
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
        let level_bytes = (level as u16 * 5).to_be_bytes();
        self.send_command(Command::SetBrightness, &level_bytes)?;
        self.send_command(Command::SetBrightness, &level_bytes)
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.orientation = orientation;
        let command = match orientation {
            Orientation::ReverseLandscape | Orientation::ReversePortrait => Command::Set180,
            _ => Command::SetOriginal,
        };
        self.send_command(command, &[])
    }

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()> {
        let (width, height) = self.size();
        if x > width {
            bail!("Image X coordinate must be <= display width");
        }
        if y > height {
            bail!("Image Y coordinate must be <= display height");
        }
        let image_width = image.width().min(width - x);
        let image_height = image.height().min(height - y);
        if image_height == 0 {
            bail!("Image height must be > 0");
        }
        if image_width == 0 {
            bail!("Image width must be > 0");
        }
        let visible = if image_width != image.width() || image_height != image.height() {
            imageops::crop_imm(image, 0, 0, image_width, image_height).to_image()
        } else {
            image.clone()
        };

        let portrait_like = matches!(self.orientation, Orientation::Portrait | Orientation::ReversePortrait);
        let (visible, x0, y0, x1, y1) = if portrait_like {
            (visible, x, y, x + image_width - 1, y + image_height - 1)
        } else {
            if self.display_width < y + image_height {
                bail!("Image is outside of the display");
            }
            (
                imageops::rotate90(&visible),
                self.display_width - y - image_height,
                x,
                self.display_width - y - 1,
                x + image_width - 1,
            )
        };

        self.send_command(Command::BlockWrite, &block_write_payload(x0, x1, y0, y1))?;
        self.send_command(Command::IntoPictureMode, &[])?;
        let rgb565 = image_to_rgb565(&visible, true);
        for chunk in rgb565.chunks(BITMAP_CHUNK_SIZE) {
            let mut line = Vec::with_capacity(chunk.len() + 1);
            line.push(BITMAP_CHUNK_PREFIX);
            line.extend_from_slice(chunk);
            self.link.write(&line)?;
        }
        self.send_command(Command::OutOfPictureMode, &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_clear_and_brightness_messages() {
        assert_eq!(command_message(Command::DisplayColor, &WHITE_RGB565.to_be_bytes()), [67, 66, 255, 255]);
        assert_eq!(command_message(Command::SetBrightness, &(25u16 * 5).to_be_bytes()), [67, 67, 0, 125]);
    }

    #[test]
    fn builds_block_write_message() {
        assert_eq!(
            command_message(Command::BlockWrite, &block_write_payload(10, 109, 300, 419)),
            [67, 65, 0, 10, 0, 109, 1, 44, 1, 163]
        );
    }

    #[test]
    fn builds_orientation_and_picture_mode_messages() {
        assert_eq!(command_message(Command::Set180, &[]), [67, 71, 0, 0]);
        assert_eq!(command_message(Command::SetOriginal, &[]), [67, 72, 0, 0]);
        assert_eq!(command_message(Command::IntoPictureMode, &[]), [68, 0, 0, 0]);
        assert_eq!(command_message(Command::OutOfPictureMode, &[]), [65, 0, 0, 0]);
    }
}
