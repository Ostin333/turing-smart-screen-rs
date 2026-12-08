// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use image::{imageops, RgbImage};
use tsm_core::Orientation;

use crate::comm::LcdComm;

const SCREENSHOT_FILE: &str = "screencap.png";
const SCREEN_BACKGROUND: image::Rgb<u8> = image::Rgb([255, 255, 255]);

pub struct Simulated {
    display_size: (u32, u32),
    orientation: Orientation,
    screen_image: RgbImage,
    output_path: PathBuf,
}

impl Simulated {
    pub fn new(display_size: (u32, u32)) -> Result<Self> {
        Self::with_output(display_size, tsm_core::paths::program_dir().join(SCREENSHOT_FILE))
    }

    pub fn with_output(display_size: (u32, u32), output_path: PathBuf) -> Result<Self> {
        let simulated = Self {
            display_size,
            orientation: Orientation::Portrait,
            screen_image: RgbImage::from_pixel(display_size.0, display_size.1, SCREEN_BACKGROUND),
            output_path,
        };
        simulated.save()?;
        Ok(simulated)
    }

    pub fn screen_image(&self) -> &RgbImage {
        &self.screen_image
    }

    fn save(&self) -> Result<()> {
        let temporary_path = self.output_path.with_extension("tmp.png");
        self.screen_image
            .save(&temporary_path)
            .with_context(|| format!("Cannot write {}", temporary_path.display()))?;
        std::fs::rename(&temporary_path, &self.output_path)
            .with_context(|| format!("Cannot write {}", self.output_path.display()))
    }
}

impl LcdComm for Simulated {
    fn native_size(&self) -> (u32, u32) {
        self.display_size
    }

    fn orientation(&self) -> Orientation {
        self.orientation
    }

    fn initialize_comm(&mut self) -> Result<()> {
        Ok(())
    }

    fn reset(&mut self) -> Result<()> {
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        self.set_orientation(self.orientation)
    }

    fn screen_off(&mut self) -> Result<()> {
        Ok(())
    }

    fn screen_on(&mut self) -> Result<()> {
        Ok(())
    }

    fn set_brightness(&mut self, _level: u8) -> Result<()> {
        Ok(())
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.orientation = orientation;
        let (width, height) = self.size();
        self.screen_image = RgbImage::from_pixel(width, height, SCREEN_BACKGROUND);
        self.save()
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
        let visible = imageops::crop_imm(image, 0, 0, image_width, image_height).to_image();
        imageops::replace(&mut self.screen_image, &visible, x as i64, y as i64);
        self.save()
    }
}
