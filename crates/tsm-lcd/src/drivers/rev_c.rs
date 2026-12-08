// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{bail, ensure, Result};
use image::{imageops, RgbImage};
use serialport::{SerialPortInfo, UsbPortInfo};
use tsm_core::Orientation;

use crate::comm::LcdComm;
use crate::serial_link::{find_port, usb_info, SerialLink};

const BAUD_RATE: u32 = 115_200;
const WAKE_RETRIES: u32 = 15;
const HELLO_ATTEMPTS: u32 = 30;
const HELLO_RESPONSE_SIZE: usize = 23;
const STATUS_RESPONSE_SIZE: usize = 1024;
const MESSAGE_BLOCK: usize = 250;
const DATA_BLOCK: usize = 249;
const DEFAULT_ROM_VERSION: i32 = 87;

pub const HELLO: [u8; 12] = [0x01, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xc5, 0xd3];
pub const OPTIONS: [u8; 11] = [0x7d, 0xef, 0x69, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x2d];
pub const RESTART: [u8; 7] = [0x84, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01];
pub const TURN_OFF: [u8; 7] = [0x83, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01];
pub const SET_BRIGHTNESS: [u8; 10] = [0x7b, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00];
pub const STOP_VIDEO: [u8; 7] = [0x79, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01];
pub const STOP_MEDIA: [u8; 7] = [0x96, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01];
pub const QUERY_STATUS: [u8; 7] = [0xcf, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01];
pub const START_DISPLAY_BITMAP: [u8; 1] = [0x2c];
pub const PRE_UPDATE_BITMAP: [u8; 7] = [0x86, 0xef, 0x69, 0x00, 0x00, 0x00, 0x01];
pub const UPDATE_BITMAP: [u8; 4] = [0xcc, 0xef, 0x69, 0x00];
pub const DISPLAY_BITMAP_2INCH: [u8; 6] = [0xc8, 0xef, 0x69, 0x00, 0x0e, 0x10];
pub const DISPLAY_BITMAP_5INCH: [u8; 6] = [0xc8, 0xef, 0x69, 0x00, 0x17, 0x70];
pub const DISPLAY_BITMAP_8INCH: [u8; 6] = [0xc8, 0xef, 0x69, 0x00, 0x38, 0x40];
pub const OPTIONS_PAYLOAD: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
pub const PADDING_NULL: u8 = 0x00;
pub const PADDING_START_DISPLAY_BITMAP: u8 = 0x2c;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubRevision {
    Unknown,
    Rev2Inch,
    Rev5Inch,
    Rev8Inch,
}

impl SubRevision {
    pub fn from_size(width: u32, height: u32) -> Self {
        match (width, height) {
            (480, 480) => Self::Rev2Inch,
            (480, 800) => Self::Rev5Inch,
            (480, 1920) => Self::Rev8Inch,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub sub_revision: SubRevision,
    pub rom_version: i32,
    pub orientation: Orientation,
    pub display_width: u32,
    pub display_height: u32,
}

impl Layout {
    pub fn width(&self) -> u32 {
        if self.orientation.is_landscape() { self.display_height } else { self.display_width }
    }

    pub fn height(&self) -> u32 {
        if self.orientation.is_landscape() { self.display_width } else { self.display_height }
    }
}

pub fn build_message(command: &[u8], payload: &[u8], padding: u8) -> Vec<u8> {
    let mut message = Vec::with_capacity(command.len() + payload.len() + MESSAGE_BLOCK);
    message.extend_from_slice(command);
    message.extend_from_slice(payload);
    let remainder = message.len() % MESSAGE_BLOCK;
    if remainder != 0 {
        message.resize(message.len() + MESSAGE_BLOCK - remainder, padding);
    }
    message
}

fn rotate_ccw(image: &RgbImage) -> RgbImage {
    imageops::rotate270(image)
}

fn rotate_cw(image: &RgbImage) -> RgbImage {
    imageops::rotate90(image)
}

fn image_to_bgra(image: &RgbImage) -> Vec<u8> {
    let mut data = Vec::with_capacity(image.as_raw().len() / 3 * 4);
    for pixel in image.pixels() {
        data.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 0xff]);
    }
    data
}

fn image_to_bgr(image: &RgbImage) -> Vec<u8> {
    let mut data = Vec::with_capacity(image.as_raw().len());
    for pixel in image.pixels() {
        data.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
    }
    data
}

fn join_chunks(data: &[u8], chunk_size: usize) -> Vec<u8> {
    let mut joined = Vec::with_capacity(data.len() + data.len() / chunk_size + 1);
    for (index, chunk) in data.chunks(chunk_size).enumerate() {
        if index > 0 {
            joined.push(0x00);
        }
        joined.extend_from_slice(chunk);
    }
    joined
}

fn big_endian(value: i64, length: usize) -> Result<Vec<u8>> {
    ensure!(value >= 0 && (length >= 8 || value < (1i64 << (8 * length))), "Value {value} does not fit in {length} bytes");
    Ok(value.to_be_bytes()[8 - length..].to_vec())
}

pub fn crop_to_display(image: &RgbImage, width: u32, height: u32) -> Cow<'_, RgbImage> {
    let crop_width = image.width().min(width);
    let crop_height = image.height().min(height);
    if crop_width == image.width() && crop_height == image.height() {
        Cow::Borrowed(image)
    } else {
        Cow::Owned(imageops::crop_imm(image, 0, 0, crop_width, crop_height).to_image())
    }
}

pub fn generate_full_image(layout: &Layout, image: &RgbImage) -> Vec<u8> {
    let rotated = if layout.sub_revision == SubRevision::Rev8Inch {
        match layout.orientation {
            Orientation::Landscape => Some(rotate_cw(image)),
            Orientation::ReverseLandscape => Some(rotate_ccw(image)),
            Orientation::Portrait => Some(imageops::rotate180(image)),
            Orientation::ReversePortrait => None,
        }
    } else {
        match layout.orientation {
            Orientation::Portrait => Some(rotate_ccw(image)),
            Orientation::ReversePortrait => Some(rotate_cw(image)),
            Orientation::ReverseLandscape => Some(imageops::rotate180(image)),
            Orientation::Landscape => None,
        }
    };
    let bgra = image_to_bgra(rotated.as_ref().unwrap_or(image));
    join_chunks(&bgra, DATA_BLOCK)
}

pub fn generate_update_image(
    layout: &Layout,
    image: &RgbImage,
    x: u32,
    y: u32,
    count: u32,
) -> Result<(Vec<u8>, Vec<u8>)> {
    ensure!(layout.sub_revision != SubRevision::Unknown, "Unsupported resolution {}x{} for revision C", layout.display_width, layout.display_height);
    let (x, y) = (i64::from(x), i64::from(y));
    let (mut x0, mut y0) = (x, y);
    let width = i64::from(layout.width());
    let height = i64::from(layout.height());
    let is_8inch = layout.sub_revision == SubRevision::Rev8Inch;
    let rotated: Option<RgbImage>;
    if is_8inch {
        match layout.orientation {
            Orientation::Landscape => {
                let r = rotate_cw(image);
                y0 = height - y - i64::from(r.width());
                rotated = Some(r);
            }
            Orientation::ReverseLandscape => {
                let r = rotate_ccw(image);
                x0 = width - x - i64::from(r.height());
                rotated = Some(r);
            }
            Orientation::Portrait => {
                let r = imageops::rotate180(image);
                x0 = height - y - i64::from(r.height());
                y0 = height - x - i64::from(r.width());
                rotated = Some(r);
            }
            Orientation::ReversePortrait => {
                x0 = y;
                y0 = x;
                rotated = None;
            }
        }
    } else {
        match layout.orientation {
            Orientation::Portrait => {
                let r = rotate_ccw(image);
                x0 = width - x - i64::from(r.height());
                rotated = Some(r);
            }
            Orientation::ReversePortrait => {
                let r = rotate_cw(image);
                y0 = height - y - i64::from(r.width());
                rotated = Some(r);
            }
            Orientation::ReverseLandscape => {
                let r = imageops::rotate180(image);
                y0 = width - x - i64::from(r.width());
                x0 = height - y - i64::from(r.height());
                rotated = Some(r);
            }
            Orientation::Landscape => {
                x0 = y;
                y0 = x;
                rotated = None;
            }
        }
    }
    let image = rotated.as_ref().unwrap_or(image);

    let (data, pixel_size) = if layout.sub_revision != SubRevision::Rev2Inch && layout.rom_version > 88 {
        (image_to_bgra(image), 4)
    } else {
        (image_to_bgr(image), 3)
    };

    let row_stride = if is_8inch { layout.display_width } else { layout.display_height };
    let mut raw = Vec::with_capacity(data.len() + data.len() / 10);
    for (row, line) in data.chunks(image.width() as usize * pixel_size).enumerate() {
        raw.extend(big_endian((x0 + row as i64) * i64::from(row_stride) + y0, 3)?);
        raw.extend(big_endian(i64::from(image.width()), 2)?);
        raw.extend_from_slice(line);
    }

    let image_size = big_endian(raw.len() as i64 + 2, 3)?;
    let mut payload = Vec::with_capacity(14);
    payload.extend_from_slice(&UPDATE_BITMAP);
    payload.extend(image_size);
    payload.extend_from_slice(&[PADDING_NULL; 3]);
    payload.extend_from_slice(&count.to_be_bytes());

    if raw.len() > MESSAGE_BLOCK {
        raw = join_chunks(&raw, DATA_BLOCK);
    }
    raw.extend_from_slice(&[0xef, 0x69]);
    Ok((raw, payload))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub message: Vec<u8>,
    pub read_size: Option<usize>,
}

fn step(command: &[u8], payload: &[u8], padding: u8, read_size: Option<usize>) -> Step {
    Step { message: build_message(command, payload, padding), read_size }
}

fn display_bitmap_command(layout: &Layout) -> Result<[u8; 6]> {
    match layout.sub_revision {
        SubRevision::Rev2Inch => Ok(DISPLAY_BITMAP_2INCH),
        SubRevision::Rev5Inch => Ok(DISPLAY_BITMAP_5INCH),
        SubRevision::Rev8Inch => Ok(DISPLAY_BITMAP_8INCH),
        SubRevision::Unknown => bail!(
            "Unsupported resolution {}x{} for revision C",
            layout.display_width,
            layout.display_height
        ),
    }
}

pub fn is_full_screen_update(layout: &Layout, image: &RgbImage, x: u32, y: u32) -> bool {
    let image = crop_to_display(image, layout.width(), layout.height());
    x == 0 && y == 0 && image.width() == layout.width() && image.height() == layout.height()
}

pub fn display_plan(layout: &Layout, image: &RgbImage, x: u32, y: u32, count: u32) -> Result<Vec<Step>> {
    let width = layout.width();
    let height = layout.height();
    let image = crop_to_display(image, width, height);
    ensure!(x <= width, "Image X coordinate must be <= display width");
    ensure!(y <= height, "Image Y coordinate must be <= display height");
    ensure!(image.width() > 0 && image.height() > 0, "Image size must be > 0");

    if is_full_screen_update(layout, &image, x, y) {
        let bitmap_command = display_bitmap_command(layout)?;
        let units = u16::try_from(layout.display_width * layout.display_width / 64)?;
        Ok(vec![
            step(&PRE_UPDATE_BITMAP, &[], PADDING_NULL, None),
            step(&START_DISPLAY_BITMAP, &[], PADDING_START_DISPLAY_BITMAP, None),
            step(&bitmap_command, &units.to_be_bytes(), PADDING_NULL, None),
            step(&[], &generate_full_image(layout, &image), PADDING_NULL, Some(STATUS_RESPONSE_SIZE)),
            step(&QUERY_STATUS, &[], PADDING_NULL, Some(STATUS_RESPONSE_SIZE)),
        ])
    } else {
        let (data, payload) = generate_update_image(layout, &image, x, y, count)?;
        Ok(vec![
            step(&[], &payload, PADDING_NULL, None),
            step(&[], &data, PADDING_NULL, None),
            step(&QUERY_STATUS, &[], PADDING_NULL, Some(STATUS_RESPONSE_SIZE)),
        ])
    }
}

pub fn brightness_message(level: u8) -> Result<Vec<u8>> {
    ensure!(level <= 100, "Brightness level must be [0-100]");
    let converted = ((f64::from(level) / 100.0) * 255.0) as u8;
    Ok(build_message(&SET_BRIGHTNESS, &[converted], PADDING_NULL))
}

pub fn options_message() -> Vec<u8> {
    build_message(&OPTIONS, &OPTIONS_PAYLOAD, PADDING_NULL)
}

pub fn printable_ascii(raw: &[u8]) -> String {
    raw.iter()
        .copied()
        .filter(|byte| (0x20..=0x7e).contains(byte) || (0x09..=0x0d).contains(byte))
        .map(char::from)
        .collect()
}

pub fn parse_rom_version(response: &str) -> i32 {
    match response.split('.').nth(2).and_then(|part| part.trim().parse::<i32>().ok()) {
        Some(version) if (80..=100).contains(&version) => version,
        Some(version) => {
            tracing::warn!("ROM version {version} may be invalid, use default ROM version {DEFAULT_ROM_VERSION}");
            DEFAULT_ROM_VERSION
        }
        None => {
            tracing::warn!("Display returned invalid or unsupported ID, use default ROM version {DEFAULT_ROM_VERSION}");
            DEFAULT_ROM_VERSION
        }
    }
}

pub fn is_sleeping_device(info: &UsbPortInfo) -> bool {
    matches!(info.serial_number.as_deref(), Some("USB7INCH" | "CT21INCH" | "CT88INCH"))
        || (info.vid == 0x1a86 && info.pid == 0xca21)
}

pub fn is_awake_device(info: &UsbPortInfo) -> bool {
    info.serial_number.as_deref() == Some("20080411")
        || (info.vid == 0x0525 && info.pid == 0xa4a7)
        || (info.vid == 0x1d6b && (info.pid == 0x0121 || info.pid == 0x0106))
}

pub fn awake_port(ports: &[SerialPortInfo]) -> Option<String> {
    find_port(ports, is_awake_device)
}

fn available_ports() -> Vec<SerialPortInfo> {
    serialport::available_ports().unwrap_or_default()
}

fn wake_up_device(port: &SerialPortInfo) {
    tracing::debug!("Waiting for device {} to be turned ON...", port.port_name);
    for _ in 0..WAKE_RETRIES {
        let _ = serialport::new(&port.port_name, BAUD_RATE)
            .timeout(Duration::from_secs(1))
            .flow_control(serialport::FlowControl::Hardware)
            .open();
        if awake_port(&available_ports()).is_some() {
            sleep(Duration::from_secs(1));
            tracing::debug!("Detected screen turned ON");
            return;
        }
        sleep(Duration::from_secs(1));
    }
    tracing::error!("Could not turn screen on after {WAKE_RETRIES} seconds, aborting.");
}

fn detect_port(ports: &[SerialPortInfo]) -> Option<String> {
    for port in ports {
        if usb_info(port).is_some_and(is_sleeping_device) {
            wake_up_device(port);
        }
    }
    awake_port(&available_ports())
}

pub struct RevC {
    link: SerialLink,
    layout: Layout,
    update_count: u32,
}

impl RevC {
    pub fn new(com_port: &str, display_size: (u32, u32)) -> Result<Self> {
        tracing::debug!("HW revision: C");
        let mut link = SerialLink::new(com_port, detect_port, BAUD_RATE);
        link.open()?;
        Ok(Self {
            link,
            layout: Layout {
                sub_revision: SubRevision::Unknown,
                rom_version: DEFAULT_ROM_VERSION,
                orientation: Orientation::Portrait,
                display_width: display_size.0,
                display_height: display_size.1,
            },
            update_count: 0,
        })
    }

    pub fn sub_revision(&self) -> SubRevision {
        self.layout.sub_revision
    }

    pub fn rom_version(&self) -> i32 {
        self.layout.rom_version
    }

    fn send_command(&mut self, command: &[u8], payload: &[u8], padding: u8, read_size: Option<usize>) -> Result<()> {
        self.link.write(&build_message(command, payload, padding))?;
        if let Some(size) = read_size {
            self.link.read(size)?;
        }
        Ok(())
    }

    fn read_hello(&mut self) -> Result<String> {
        self.send_command(&HELLO, &[], PADDING_NULL, None)?;
        let response = printable_ascii(&self.link.read(HELLO_RESPONSE_SIZE)?);
        self.link.flush_input();
        tracing::debug!("Display ID returned: {response}");
        Ok(response)
    }

    fn hello(&mut self) -> Result<()> {
        self.layout.sub_revision = SubRevision::Unknown;
        self.link.flush_input();
        let mut response = self.read_hello()?;
        let mut attempts = 1;
        while !response.starts_with("chs_") {
            ensure!(attempts < HELLO_ATTEMPTS, "Display did not return a valid ID after {HELLO_ATTEMPTS} attempts");
            tracing::warn!("Display returned invalid or unsupported ID, try again in 1 second");
            sleep(Duration::from_secs(1));
            response = self.read_hello()?;
            attempts += 1;
        }

        self.layout.sub_revision = SubRevision::from_size(self.layout.display_width, self.layout.display_height);
        if self.layout.sub_revision == SubRevision::Unknown {
            tracing::error!(
                "Unsupported resolution {}x{} for revision C",
                self.layout.display_width,
                self.layout.display_height
            );
        }
        self.layout.rom_version = parse_rom_version(&response);
        tracing::debug!(
            "HW sub-revision detected: {:?}, ROM version: {}",
            self.layout.sub_revision,
            self.layout.rom_version
        );
        Ok(())
    }
}

impl LcdComm for RevC {
    fn native_size(&self) -> (u32, u32) {
        (self.layout.display_width, self.layout.display_height)
    }

    fn orientation(&self) -> Orientation {
        self.layout.orientation
    }

    fn initialize_comm(&mut self) -> Result<()> {
        self.hello()
    }

    fn reset(&mut self) -> Result<()> {
        tracing::info!("Display reset (COM port may change)...");
        self.send_command(&RESTART, &[], PADDING_NULL, None)?;
        self.link.close();
        for _ in 0..15 {
            if awake_port(&available_ports()).is_some() {
                sleep(Duration::from_secs(1));
            }
        }
        for _ in 0..15 {
            if awake_port(&available_ports()).is_none() {
                sleep(Duration::from_secs(1));
            }
        }
        self.link.open()
    }

    fn clear(&mut self) -> Result<()> {
        let backup_orientation = self.layout.orientation;
        self.set_orientation(Orientation::Portrait)?;
        let blank = RgbImage::from_pixel(self.layout.width(), self.layout.height(), image::Rgb([255, 255, 255]));
        self.display_image(&blank, 0, 0)?;
        self.set_orientation(backup_orientation)
    }

    fn screen_off(&mut self) -> Result<()> {
        self.send_command(&STOP_VIDEO, &[], PADDING_NULL, None)?;
        self.send_command(&STOP_MEDIA, &[], PADDING_NULL, Some(STATUS_RESPONSE_SIZE))?;
        self.send_command(&TURN_OFF, &[], PADDING_NULL, None)
    }

    fn screen_on(&mut self) -> Result<()> {
        self.send_command(&STOP_VIDEO, &[], PADDING_NULL, None)?;
        self.send_command(&STOP_MEDIA, &[], PADDING_NULL, Some(STATUS_RESPONSE_SIZE))
    }

    fn set_brightness(&mut self, level: u8) -> Result<()> {
        self.link.write(&brightness_message(level)?)
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.layout.orientation = orientation;
        self.link.write(&options_message())
    }

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()> {
        let steps = display_plan(&self.layout, image, x, y, self.update_count)?;
        if !is_full_screen_update(&self.layout, image, x, y) {
            self.update_count = self.update_count.wrapping_add(1);
        }
        for step in steps {
            self.link.write(&step.message)?;
            if let Some(size) = step.read_size {
                self.link.read(size)?;
            }
        }
        Ok(())
    }
}
