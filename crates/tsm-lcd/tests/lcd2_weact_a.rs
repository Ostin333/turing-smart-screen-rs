// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(clippy::type_complexity)]

use image::{Rgb, RgbImage};
use sha2::{Digest, Sha256};
use tsm_core::Orientation;
use tsm_lcd::drivers::weact_a::*;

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
fn weact_a_commands_match_python() {
    assert_eq!(hex(&brightness_command(37).unwrap()), "035ee8030a");
    assert_eq!(hex(&brightness_command(100).unwrap()), "03ffe8030a");
    assert!(brightness_command(101).is_err());
    assert_eq!(hex(&orientation_command(Orientation::ReverseLandscape)), "02030a");
    assert_eq!(hex(&full_command(320, 480, (0, 0, 0))), "04000000003f01df0100000a");
    assert_eq!(hex(&full_command(320, 480, (10, 200, 255))), "04000000003f01df015f0e0a");
    assert_eq!(hex(&full_command(480, 320, (255, 255, 255))), "0400000000df013f01ffff0a");
    assert_eq!(hex(&free_command()), "070a");
    assert_eq!(hex(&version_request()), "c20a");
    let sensor_cases: [(u32, Option<&str>); 6] = [(1000, Some("06e8030a")), (0, Some("0600000a")), (200, None), (500, Some("06f4010a")), (65535, Some("06ffff0a")), (70000, None)];
    for (time, expected) in sensor_cases {
        assert_eq!(sensor_report_command(time).map(|command| hex(&command)).as_deref(), expected, "{time}");
    }
}

#[test]
fn weact_a_bitmaps_match_python() {
    let cases: [(u32, u32, u32, u32, &str, usize, [usize; 2], usize, &str); 4] = [
        (40, 30, 7, 9, "05070009002e0026000a", 2, [1280, 1120], 2400, "e3354e5c89be00ed4cf4fc2b9b8416f9738d4bfbfd14e9c4fc59ff70333a4663"),
        (320, 480, 0, 0, "05000000003f01df010a", 240, [1280, 1280], 307200, "a3a424d7900035ae84b98be57a03d1bd64cdb7b1dfec96370335e80810e1f68f"),
        (320, 4, 0, 10, "0500000a003f010d000a", 2, [1280, 1280], 2560, "e19dffb6e03018030545cf881525f7bc42b5450b6c9bb0f4a83bf67ab4946d4c"),
        (1, 1, 319, 479, "053f01df013f01df010a", 1, [2, 0], 2, "96a296d224f285c67bee93c30f8a309157f0daa35dc5b87e410b78630a09cfc7"),
    ];
    for (image_width, image_height, x, y, header, chunks, first, total, hash) in cases {
        let image = gradient(image_width, image_height);
        let request = bitmap_request(&image, x, y, 320, 480).unwrap();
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
    let oversized = gradient(320 + 1, 4);
    assert!(bitmap_request(&oversized, 1, 0, 320, 480).is_err());
    assert!(bitmap_request(&gradient(2, 2), 320 - 1, 0, 320, 480).is_err());
}
