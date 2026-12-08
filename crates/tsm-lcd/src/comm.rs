// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::Result;
use image::RgbImage;
use tsm_core::{Orientation, Rgb};

pub trait LcdComm: Send {
    fn native_size(&self) -> (u32, u32);

    fn orientation(&self) -> Orientation;

    fn initialize_comm(&mut self) -> Result<()>;

    fn reset(&mut self) -> Result<()>;

    fn clear(&mut self) -> Result<()>;

    fn screen_off(&mut self) -> Result<()>;

    fn screen_on(&mut self) -> Result<()>;

    fn set_brightness(&mut self, level: u8) -> Result<()>;

    fn set_backplate_led_color(&mut self, _color: Rgb) -> Result<()> {
        Ok(())
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()>;

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()>;

    fn size(&self) -> (u32, u32) {
        let (width, height) = self.native_size();
        if self.orientation().is_landscape() { (height, width) } else { (width, height) }
    }
}
