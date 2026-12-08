// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(clippy::type_complexity)]

use image::{Rgb, RgbImage};
use sha2::{Digest, Sha256};
use tsm_core::Orientation;
use tsm_lcd::drivers::weact_a::{is_weact_a_port, bitmap_request, brightness_command, free_command, full_command, image_to_rgb565_le, orientation_command, version_request};

fn gradient(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, y| Rgb([((x * 7 + y * 3) & 255) as u8, ((x * 5 + y * 11) & 255) as u8, ((x + y * 13) & 255) as u8]))
}

fn sha(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn weact_b_commands_match_python() {
    assert_eq!(hex(&brightness_command(37).unwrap()), "035ee8030a");
    assert_eq!(hex(&brightness_command(100).unwrap()), "03ffe8030a");
    assert!(brightness_command(101).is_err());
    assert_eq!(hex(&orientation_command(Orientation::ReverseLandscape)), "02030a");
    assert_eq!(hex(&full_command(80, 160, (0, 0, 0))), "04000000004f009f0000000a");
    assert_eq!(hex(&full_command(80, 160, (10, 200, 255))), "04000000004f009f005f0e0a");
    assert_eq!(hex(&full_command(160, 80, (255, 255, 255))), "04000000009f004f00ffff0a");
    assert_eq!(hex(&free_command()), "070a");
    assert_eq!(hex(&version_request()), "c20a");
}

#[test]
fn weact_b_bitmaps_match_python() {
    let cases: [(u32, u32, u32, u32, &str, usize, [usize; 2], usize, &str); 4] = [
        (40, 30, 7, 9, "05070009002e0026000a", 8, [320, 320], 2400, "e3354e5c89be00ed4cf4fc2b9b8416f9738d4bfbfd14e9c4fc59ff70333a4663"),
        (80, 160, 0, 0, "05000000004f009f000a", 80, [320, 320], 25600, "48de3ae82d64bf1d6317126d971676ccc1229c4e132eb9ec516e6a58995e92c4"),
        (80, 4, 0, 10, "0500000a004f000d000a", 2, [320, 320], 640, "8990de351dd1bf4462d9d78317df123e34a7100631099fabbd1f4c457f1fb98a"),
        (1, 1, 79, 159, "054f009f004f009f000a", 1, [2, 0], 2, "96a296d224f285c67bee93c30f8a309157f0daa35dc5b87e410b78630a09cfc7"),
    ];
    for (image_width, image_height, x, y, header, chunks, first, total, hash) in cases {
        let image = gradient(image_width, image_height);
        let request = bitmap_request(&image, x, y, 80, 160).unwrap();
        let data = image_to_rgb565_le(&image);
        assert_eq!(hex(&request.header), header);
        assert_eq!(data.len(), total);
        assert_eq!(sha(&data), hash);
        let pieces: Vec<&[u8]> = data.chunks(request.chunk_size).collect();
        assert_eq!(pieces.len(), chunks);
        assert_eq!(pieces[0].len(), first[0]);
        if pieces.len() > 1 {
            assert_eq!(pieces[1].len(), first[1]);
        }
    }
    let oversized = gradient(80 + 1, 4);
    assert!(bitmap_request(&oversized, 1, 0, 80, 160).is_err());
    assert!(bitmap_request(&gradient(2, 2), 80 - 1, 0, 80, 160).is_err());
}

#[test]
fn weact_a_and_b_detection_rules() {
    use serialport::UsbPortInfo;
    use tsm_lcd::drivers::weact_b::is_weact_b_port;
    let info = |vid, pid, serial: Option<&str>| UsbPortInfo { vid, pid, serial_number: serial.map(str::to_owned), manufacturer: None, product: None };
    assert!(is_weact_a_port(&info(0x1a86, 0xfe0c, None)));
    assert!(is_weact_a_port(&info(1, 2, Some("AB123"))));
    assert!(!is_weact_a_port(&info(1, 2, Some("AD123"))));
    assert!(is_weact_b_port(&info(0x1a86, 0xfe0c, None)));
    assert!(is_weact_b_port(&info(1, 2, Some("AD123"))));
    assert!(!is_weact_b_port(&info(1, 2, Some("AB123"))));
}
