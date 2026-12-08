// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::time::Duration;

use anyhow::{bail, ensure, Context, Result};
use cbc::cipher::block_padding::NoPadding;
use cbc::cipher::{BlockModeEncrypt, KeyIvInit};
use chrono::{Local, Timelike};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{imageops, DynamicImage, ImageEncoder, RgbImage, RgbaImage};
use nusb::transfer::{Buffer, Bulk, In, Out};
use nusb::{Endpoint, MaybeFuture};
use tsm_core::Orientation;

use crate::comm::LcdComm;

pub const VENDOR_ID: u16 = 0x1cbe;

pub const PRODUCT_IDS: [(u16, (u32, u32)); 7] = [
    (0x0028, (480, 480)),
    (0x0046, (320, 960)),
    (0x0050, (720, 1280)),
    (0x0080, (800, 1280)),
    (0x0088, (480, 1920)),
    (0x0092, (462, 1920)),
    (0x0123, (720, 1920)),
];

pub const MAX_CHUNK_BYTES: usize = 1024 * 1024;
pub const MAX_IMAGE_PAYLOAD: usize = MAX_CHUNK_BYTES;
pub const CMD_UPLOAD_JPEG: u8 = 101;
pub const CMD_UPLOAD_PNG: u8 = 102;
pub const CMD_STOP_STREAM: u8 = 123;
pub const PACKET_SIZE: usize = 500;
pub const ENCRYPTED_PACKET_SIZE: usize = 512;

const DES_KEY: &[u8; 8] = b"slv3tuzx";
const TRANSFER_TIMEOUT: Duration = Duration::from_millis(2000);
const FLUSH_TIMEOUT: Duration = Duration::from_millis(100);
const FLUSH_ATTEMPTS: usize = 5;
const IN_READ_SIZE: usize = 512;
const DEFAULT_BRIGHTNESS: u8 = 25;
const SYNC_DELAY: Duration = Duration::from_millis(200);

const CLEAR_IMAGE_PREFIX: [u8; 112] = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x01, 0xe0, 0x00, 0x00, 0x07, 0x80, 0x08, 0x06, 0x00, 0x00, 0x00, 0x16, 0xf0, 0x84, 0xf5, 0x00, 0x00, 0x00, 0x01, 0x73, 0x52, 0x47, 0x42, 0x00, 0xae, 0xce, 0x1c, 0xe9, 0x00, 0x00, 0x00, 0x04, 0x67, 0x41, 0x4d, 0x41, 0x00, 0x00, 0xb1, 0x8f, 0x0b, 0xfc, 0x61, 0x05, 0x00, 0x00, 0x00, 0x09, 0x70, 0x48, 0x59, 0x73, 0x00, 0x00, 0x0e, 0xc3, 0x00, 0x00, 0x0e, 0xc3, 0x01, 0xc7, 0x6f, 0xa8, 0x64, 0x00, 0x00, 0x0e, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x5e, 0xed, 0xc1, 0x01, 0x0d, 0x00, 0x00, 0x00, 0xc2, 0xa0, 0xf7, 0x4f, 0x6d, 0x0f, 0x07, 0x14, 0x00, 0x00, 0x00, 0x00];
const CLEAR_IMAGE_ZEROS: usize = 3568;
const CLEAR_IMAGE_SUFFIX: [u8; 23] = [0x00, 0xf0, 0x66, 0x4a, 0xc8, 0x00, 0x01, 0x11, 0x9d, 0x82, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82];

type DesCbcEncryptor = cbc::Encryptor<des::Des>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageInfo {
    pub total: u32,
    pub used: u32,
    pub valid: u32,
}

pub fn product_size(product_id: u16) -> Option<(u32, u32)> {
    PRODUCT_IDS.iter().find(|(id, _)| *id == product_id).map(|(_, size)| *size)
}

pub fn milliseconds_since_midnight() -> u32 {
    let now = Local::now();
    now.num_seconds_from_midnight() * 1000 + now.nanosecond() / 1_000_000
}

pub fn build_command_packet_header_at(command: u8, timestamp_ms: u32) -> Vec<u8> {
    let mut packet = vec![0u8; PACKET_SIZE];
    packet[0] = command;
    packet[2] = 0x1a;
    packet[3] = 0x6d;
    packet[4..8].copy_from_slice(&timestamp_ms.to_le_bytes());
    packet
}

pub fn build_command_packet_header(command: u8) -> Vec<u8> {
    build_command_packet_header_at(command, milliseconds_since_midnight())
}

pub fn encrypt_with_des(key: &[u8; 8], data: &[u8]) -> Vec<u8> {
    let padded_len = data.len().div_ceil(8) * 8;
    let mut buffer = data.to_vec();
    buffer.resize(padded_len, 0);
    DesCbcEncryptor::new(key.into(), key.into())
        .encrypt_padded::<NoPadding>(&mut buffer, padded_len)
        .expect("buffer is block aligned");
    buffer
}

pub fn encrypt_command_packet(data: &[u8]) -> Vec<u8> {
    let encrypted = encrypt_with_des(DES_KEY, data);
    let mut packet = vec![0u8; ENCRYPTED_PACKET_SIZE];
    packet[..encrypted.len()].copy_from_slice(&encrypted);
    packet[510] = 161;
    packet[511] = 26;
    packet
}

pub fn upload_payload_at(command: u8, data: &[u8], timestamp_ms: u32) -> Vec<u8> {
    let mut packet = build_command_packet_header_at(command, timestamp_ms);
    set_u32_be(&mut packet, 8, data.len() as u32);
    let mut payload = encrypt_command_packet(&packet);
    payload.extend_from_slice(data);
    payload
}

pub fn set_u32_be(packet: &mut [u8], offset: usize, value: u32) {
    packet[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

pub fn clear_image_png() -> Vec<u8> {
    let mut data = Vec::with_capacity(CLEAR_IMAGE_PREFIX.len() + CLEAR_IMAGE_ZEROS + CLEAR_IMAGE_SUFFIX.len());
    data.extend_from_slice(&CLEAR_IMAGE_PREFIX);
    data.resize(data.len() + CLEAR_IMAGE_ZEROS, 0);
    data.extend_from_slice(&CLEAR_IMAGE_SUFFIX);
    data
}

pub fn encode_png(image: &RgbaImage) -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    PngEncoder::new_with_quality(&mut buffer, CompressionType::Best, FilterType::Adaptive).write_image(
        image.as_raw(),
        image.width(),
        image.height(),
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(buffer)
}

pub fn encode_jpeg_under_limit(image: &RgbaImage, max_bytes: usize, quality: u8) -> Result<Vec<u8>> {
    let rgb = DynamicImage::ImageRgba8(image.clone()).to_rgb8();
    let mut best: Vec<u8> = Vec::new();
    let mut quality = quality;
    while quality >= 1 {
        let mut buffer = Vec::new();
        JpegEncoder::new_with_quality(&mut buffer, quality).encode_image(&rgb)?;
        if best.is_empty() || buffer.len() < best.len() {
            best = buffer.clone();
        }
        if buffer.len() <= max_bytes {
            return Ok(buffer);
        }
        quality = if quality > 10 { quality - 5 } else { quality - 1 };
    }
    bail!("Could not transcode JPEG under max_bytes: {} > {max_bytes}", best.len())
}

pub fn paste_rgb(state: &mut RgbaImage, image: &RgbImage, x: u32, y: u32) {
    for (px, py, pixel) in image.enumerate_pixels() {
        let (tx, ty) = (x.saturating_add(px), y.saturating_add(py));
        if tx < state.width() && ty < state.height() {
            state.put_pixel(tx, ty, image::Rgba([pixel[0], pixel[1], pixel[2], 255]));
        }
    }
}

pub fn orient_state(state: &RgbaImage, orientation: Orientation) -> RgbaImage {
    match orientation {
        Orientation::Landscape => imageops::rotate90(state),
        Orientation::ReverseLandscape => imageops::rotate270(state),
        Orientation::Portrait => imageops::rotate180(state),
        Orientation::ReversePortrait => state.clone(),
    }
}

pub fn compose_frame(
    state: &mut RgbaImage,
    image: &RgbImage,
    x: u32,
    y: u32,
    orientation: Orientation,
    display_size: (u32, u32),
) -> RgbaImage {
    let image = super::rev_c::crop_to_display(image, display_size.0, display_size.1);
    paste_rgb(state, &image, x, y);
    orient_state(state, orientation)
}

pub fn convert_brightness(level: u8) -> Result<u8> {
    ensure!(level <= 100, "Brightness level must be [0-100]");
    Ok((f64::from(level) / 100.0 * 102.0) as u8)
}

pub fn response_ok(response: Option<&[u8]>) -> bool {
    response.is_some_and(|data| data.get(1) == Some(&0xc8) || data.get(8) == Some(&0xc8))
}

pub fn path_packet_at(command: u8, path: &str, timestamp_ms: u32) -> Result<Vec<u8>> {
    ensure!(path.is_ascii(), "Remote path must be ASCII: {path}");
    let bytes = path.as_bytes();
    ensure!(16 + bytes.len() <= PACKET_SIZE, "Remote path is too long: {path}");
    let mut packet = build_command_packet_header_at(command, timestamp_ms);
    set_u32_be(&mut packet, 8, bytes.len() as u32);
    packet[16..16 + bytes.len()].copy_from_slice(bytes);
    Ok(packet)
}

struct UsbLink {
    out: Endpoint<Bulk, Out>,
    input: Endpoint<Bulk, In>,
    in_read_size: usize,
}

impl UsbLink {
    fn read(&mut self, timeout: Duration) -> Result<Vec<u8>, nusb::transfer::TransferError> {
        let completion = self.input.transfer_blocking(Buffer::new(self.in_read_size), timeout);
        completion.status?;
        Ok(completion.buffer[..completion.actual_len].to_vec())
    }

    fn flush(&mut self) {
        for _ in 0..FLUSH_ATTEMPTS {
            if self.read(FLUSH_TIMEOUT).is_err() {
                break;
            }
        }
    }

    fn write_to_device(&mut self, data: &[u8]) -> Option<Vec<u8>> {
        let completion = self.out.transfer_blocking(Buffer::from(data.to_vec()), TRANSFER_TIMEOUT);
        if let Err(error) = completion.status {
            tracing::warn!("USB write error: {error}");
            return None;
        }
        match self.read(TRANSFER_TIMEOUT) {
            Ok(response) => {
                self.flush();
                Some(response)
            }
            Err(error) => {
                tracing::warn!("USB read error: {error}");
                None
            }
        }
    }
}

fn open_link() -> Result<(UsbLink, u16)> {
    let devices: Vec<nusb::DeviceInfo> = nusb::list_devices().wait()?.collect();
    let (info, product_id) = PRODUCT_IDS
        .iter()
        .find_map(|(product_id, _)| {
            devices
                .iter()
                .find(|device| device.vendor_id() == VENDOR_ID && device.product_id() == *product_id)
                .map(|device| (device, *product_id))
        })
        .context("USB device not found")?;
    let device = info.open().wait()?;
    if let Some(configuration) = device.configurations().next().map(|config| config.configuration_value())
        && let Err(error) = device.set_configuration(configuration).wait()
    {
        tracing::warn!("set_configuration() failed: {error}");
    }
    let interface = device.detach_and_claim_interface(0).wait()?;
    let descriptor = interface.descriptor().context("USB interface 0 not found")?;
    let mut out_address = None;
    let mut in_address = None;
    for endpoint in descriptor.endpoints() {
        if endpoint.address() & 0x80 == 0 {
            out_address.get_or_insert(endpoint.address());
        } else {
            in_address.get_or_insert(endpoint.address());
        }
    }
    let out = interface.endpoint::<Bulk, Out>(out_address.context("Could not find USB endpoints")?)?;
    let input = interface.endpoint::<Bulk, In>(in_address.context("Could not find USB endpoints")?)?;
    let max_packet = input.max_packet_size().max(1);
    let in_read_size = IN_READ_SIZE.div_ceil(max_packet) * max_packet;
    Ok((UsbLink { out, input, in_read_size }, product_id))
}

pub struct TuringUsb {
    link: UsbLink,
    product_id: u16,
    display_size: (u32, u32),
    orientation: Orientation,
    current_state: RgbaImage,
}

impl TuringUsb {
    pub fn new(_com_port: &str, _display_size: (u32, u32)) -> Result<Self> {
        let (link, product_id) = open_link()?;
        let display_size = product_size(product_id).context("Unknown Turing USB product")?;
        let mut display = Self {
            link,
            product_id,
            display_size,
            orientation: Orientation::Portrait,
            current_state: RgbaImage::new(1, 1),
        };
        display.reset_state();
        Ok(display)
    }

    pub fn product_id(&self) -> u16 {
        self.product_id
    }

    fn reset_state(&mut self) {
        let (width, height) = self.size();
        self.current_state = RgbaImage::new(width, height);
    }

    fn send_packet(&mut self, packet: &[u8]) -> Option<Vec<u8>> {
        self.link.write_to_device(&encrypt_command_packet(packet))
    }

    fn send_with_payload(&mut self, packet: &[u8], payload: &[u8]) -> Option<Vec<u8>> {
        let mut data = encrypt_command_packet(packet);
        data.extend_from_slice(payload);
        self.link.write_to_device(&data)
    }

    fn send_simple(&mut self, command: u8) -> Option<Vec<u8>> {
        self.send_packet(&build_command_packet_header(command))
    }

    pub fn send_sync_command(&mut self) -> Option<Vec<u8>> {
        tracing::debug!("Sending Sync Command (ID 10)");
        self.send_simple(10)
    }

    pub fn delay_sync(&mut self) -> Option<Vec<u8>> {
        let response = self.send_sync_command();
        std::thread::sleep(SYNC_DELAY);
        response
    }

    pub fn send_restart_device_command(&mut self) -> Option<Vec<u8>> {
        tracing::debug!("Sending Restart Command (ID 11)");
        self.send_simple(11)
    }

    pub fn send_brightness_command(&mut self, brightness: u8) -> Option<Vec<u8>> {
        tracing::debug!("Sending Brightness Command (ID 14), brightness = {brightness}");
        let mut packet = build_command_packet_header(14);
        packet[8] = brightness;
        self.send_packet(&packet)
    }

    pub fn send_frame_rate_command(&mut self, frame_rate: u8) -> Option<Vec<u8>> {
        tracing::debug!("Sending Frame Rate Command (ID 15), frame rate = {frame_rate}");
        let mut packet = build_command_packet_header(15);
        packet[8] = frame_rate;
        self.send_packet(&packet)
    }

    pub fn send_refresh_storage_command(&mut self) -> Option<StorageInfo> {
        tracing::debug!("Sending Refresh Storage Command (ID 100)");
        let response = self.send_simple(100)?;
        let read = |offset: usize| -> Option<u32> {
            Some(u32::from_le_bytes(response.get(offset..offset + 4)?.try_into().ok()?))
        };
        Some(StorageInfo { total: read(8)?, used: read(12)?, valid: read(16)? })
    }

    pub fn send_save_settings_command(
        &mut self,
        brightness: u8,
        startup: u8,
        reserved: u8,
        rotation: u8,
        sleep: u8,
        offline: u8,
    ) -> Option<Vec<u8>> {
        tracing::debug!("Sending Save Settings Command (ID 125)");
        let mut packet = build_command_packet_header(125);
        packet[8..14].copy_from_slice(&[brightness, startup, reserved, rotation, sleep, offline]);
        self.send_packet(&packet)
    }

    pub fn send_image(&mut self, png: &[u8]) -> Option<Vec<u8>> {
        self.link.write_to_device(&upload_payload_at(CMD_UPLOAD_PNG, png, milliseconds_since_midnight()))
    }

    pub fn send_jpeg(&mut self, jpeg: &[u8]) -> Option<Vec<u8>> {
        self.link.write_to_device(&upload_payload_at(CMD_UPLOAD_JPEG, jpeg, milliseconds_since_midnight()))
    }

    pub fn send_image_auto(&mut self, image: &RgbaImage, max_bytes: usize) -> Result<()> {
        let png = encode_png(image)?;
        if png.len() <= max_bytes {
            self.send_image(&png);
        } else {
            let jpeg = encode_jpeg_under_limit(image, max_bytes, 90)?;
            self.send_jpeg(&jpeg);
        }
        Ok(())
    }

    pub fn clear_image(&mut self) -> Option<Vec<u8>> {
        self.send_image(&clear_image_png())
    }

    pub fn stop_stream(&mut self) -> Option<Vec<u8>> {
        self.send_simple(CMD_STOP_STREAM)
    }

    pub fn open_remote_file(&mut self, path: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.send_packet(&path_packet_at(38, path, milliseconds_since_midnight())?))
    }

    pub fn delete_remote_file(&mut self, path: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.send_packet(&path_packet_at(40, path, milliseconds_since_midnight())?))
    }

    pub fn play_remote_file(&mut self, path: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.send_packet(&path_packet_at(98, path, milliseconds_since_midnight())?))
    }

    pub fn play_remote_file_alternate(&mut self, path: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.send_packet(&path_packet_at(110, path, milliseconds_since_midnight())?))
    }

    pub fn play_remote_image(&mut self, path: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.send_packet(&path_packet_at(113, path, milliseconds_since_midnight())?))
    }

    pub fn write_remote_file(&mut self, local_path: &Path) -> Result<bool> {
        let data = std::fs::read(local_path)?;
        let total = data.len();
        let mut sent = 0;
        for (index, chunk) in data.chunks(MAX_CHUNK_BYTES).enumerate() {
            sent += chunk.len();
            let is_last = sent >= total;
            let mut packet = build_command_packet_header(39);
            set_u32_be(&mut packet, 8, MAX_CHUNK_BYTES as u32);
            set_u32_be(&mut packet, 12, chunk.len() as u32);
            if is_last {
                packet[16] = 1;
            }
            let mut response = self.send_with_payload(&packet, chunk);
            if !response_ok(response.as_deref()) {
                let mut legacy = build_command_packet_header(39);
                set_u32_be(&mut legacy, 8, chunk.len() as u32);
                response = self.send_with_payload(&legacy, chunk);
            }
            if response.is_none() {
                tracing::error!("Write command failed at chunk {}", index + 1);
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn upload_png(&mut self, local_path: &Path) -> Result<bool> {
        let name = local_path.file_name().and_then(|name| name.to_str()).context("Invalid file name")?;
        let is_png = local_path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("png"));
        ensure!(is_png, "Unsupported file type. Only .png is supported");
        let device_path = format!("/tmp/sdcard/mmcblk0p1/img/{name}");
        if self.open_remote_file(&device_path)?.is_none() {
            tracing::error!("Failed to open remote file for writing.");
            return Ok(false);
        }
        self.write_remote_file(local_path)
    }
}

impl LcdComm for TuringUsb {
    fn native_size(&self) -> (u32, u32) {
        self.display_size
    }

    fn orientation(&self) -> Orientation {
        self.orientation
    }

    fn initialize_comm(&mut self) -> Result<()> {
        self.send_sync_command();
        Ok(())
    }

    fn reset(&mut self) -> Result<()> {
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        self.clear_image();
        Ok(())
    }

    fn screen_off(&mut self) -> Result<()> {
        self.clear()?;
        self.set_brightness(0)
    }

    fn screen_on(&mut self) -> Result<()> {
        self.set_brightness(DEFAULT_BRIGHTNESS)
    }

    fn set_brightness(&mut self, level: u8) -> Result<()> {
        let converted = convert_brightness(level)?;
        self.send_brightness_command(converted);
        Ok(())
    }

    fn set_orientation(&mut self, orientation: Orientation) -> Result<()> {
        self.orientation = orientation;
        self.reset_state();
        Ok(())
    }

    fn display_image(&mut self, image: &RgbImage, x: u32, y: u32) -> Result<()> {
        let (width, height) = self.size();
        let frame = compose_frame(&mut self.current_state, image, x, y, self.orientation, (width, height));
        self.send_image_auto(&frame, MAX_IMAGE_PAYLOAD)
    }
}
