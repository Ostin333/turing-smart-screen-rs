// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(clippy::type_complexity)]

use image::{Rgb, RgbImage, RgbaImage};
use sha2::{Digest, Sha256};
use tsm_core::Orientation;
use tsm_lcd::drivers::turing_usb::*;

fn gradient(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, y| Rgb([((x * 7 + y * 3) & 255) as u8, ((x * 5 + y * 11) & 255) as u8, ((x + y * 13) & 255) as u8]))
}

fn sha(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

const TIMESTAMP: u32 = 1234567;

#[test]
fn des_matches_python() {
    let key = b"slv3tuzx";
    assert_eq!(hex(&encrypt_with_des(key, &(0..13).collect::<Vec<u8>>())), "f8859f15bc14d88b0901fc959ee593df");
    assert_eq!(hex(&encrypt_with_des(key, &(0..16).collect::<Vec<u8>>())), "f8859f15bc14d88bb5601645ab4d7401");
}

#[test]
fn command_packets_match_python() {
    let cases: [(u8, &[(usize, u8)], &str, &str); 6] = [
        (14, &[(8, 40)], "8418f79b657f044140f71e4aa5ea7d15", "bceba6fe2876dfb80f5c754d0154290c6c335e43cbfcff38c0fc2dc94723979b"),
        (10, &[], "4d0d7dd74ae72dcc17223a746b3f9a35", "0a01b00129ee17400e25f998e9329d4f206ac416efb896b40d26e90ecd429c25"),
        (15, &[(8, 25)], "8dffa85f09822598922cbb7b157716db", "62fd0d75d5745527d675f03ca44928e329e76cab810362f9a31cd37647475f7d"),
        (125, &[(8, 1), (9, 2), (10, 3), (11, 4), (12, 5), (13, 6)], "fff9e638502546df811161e35afdf773", "43438e55202e29f758ea9805f0ab97db0bc001c3f313951f81180bb6ed39b165"),
        (11, &[], "adf86e64cc55dd353537e0507bda82b1", "6b24bfc874f88f40b079a6dcf2ea68d5143cff6962deb56f2cbd2a88174ab859"),
        (123, &[], "d719a87508769d21c4dcfa57fde26f8b", "071389192e73393a9edcd1c180733c8dacb6cecbb0562fcedd5f263a09910a99"),
    ];
    for (command, edits, prefix, hash) in cases {
        let mut packet = build_command_packet_header_at(command, TIMESTAMP);
        for (index, value) in edits {
            packet[*index] = *value;
        }
        let encrypted = encrypt_command_packet(&packet);
        assert_eq!(encrypted.len(), 512);
        assert_eq!(hex(&encrypted[..16]), prefix);
        assert_eq!(sha(&encrypted), hash);
        assert_eq!(encrypted[510..], [161, 26]);
    }
}

#[test]
fn upload_payloads_match_python() {
    let clear = upload_payload_at(CMD_UPLOAD_PNG, &clear_image_png(), TIMESTAMP);
    assert_eq!(clear.len(), 4215);
    assert_eq!(sha(&clear), "c320b36e396d77d067e6fac6dfab1a722a84325d022817a2f0e621f90465f7ac");
    assert_eq!(clear_image_png().len(), 3703);
    let image = upload_payload_at(CMD_UPLOAD_PNG, b"\x89PNGdata1234", TIMESTAMP);
    assert_eq!(sha(&image), "e6f1f38d67c273a3c2822eeb70285784aa5e8870307a9120629a15dab7ff9f64");
    let jpeg = upload_payload_at(CMD_UPLOAD_JPEG, &(0..200).map(|value| value as u8).collect::<Vec<u8>>(), TIMESTAMP);
    assert_eq!(sha(&jpeg), "1c2e93ce9392c53cfebcf958415f171005f089a18a0b85546d697968eef837de");
}

#[test]
fn path_packets_match_python() {
    let cases: [(u8, &str, &str); 5] = [
        (38, "/tmp/sdcard/mmcblk0p1/img/a.png", "d87e117c2a54d9583ed7650b7eebda08fb34be7f0bb08363667a34b5335ea028"),
        (40, "/tmp/x.png", "42afb73f49d44b057c6df865cf4e741296ceb41d8dd223798079e0f6f2555ad2"),
        (98, "/tmp/x.h264", "dbaf31ae040b9fcdd696c85aa7da5d07ffb47e356edfc6a69ebff4acb4a7997d"),
        (110, "/tmp/x.h264", "c856c34d27dea2f3f1da70c6a905490c41851343818dcee0badd09bd6955a611"),
        (113, "/tmp/x.png", "65f9244698d595fe61979a90fdd080bbf9794484904c2d3546fe12f48790f6fe"),
    ];
    for (command, path, hash) in cases {
        let packet = path_packet_at(command, path, TIMESTAMP).unwrap();
        assert_eq!(sha(&encrypt_command_packet(&packet)), hash, "{path}");
    }
    assert!(path_packet_at(38, &"a".repeat(600), TIMESTAMP).is_err());
}

#[test]
fn composed_frames_match_python() {
    let display_size = (320, 960);
    let cases: [(Orientation, [((u32, u32), u32, u32, (u32, u32), &str); 4]); 4] = [
        (Orientation::Portrait, [((60, 40), 0, 0, (320, 960), "fe984f31633f98ea3e29284e128b627862e212139b796eebe63b57e382c9ae63"), ((50, 70), 10, 20, (320, 960), "0e7925fc5df136834c3c2dabab2037a3d8c1b351b931e19f4350e63e2124dac2"), ((350, 25), 0, 5, (320, 960), "bf73e0ea25577500a379af9c9a3e1175ec92be2ac1853a4fa89c2cc4a4a054f1"), ((30, 30), 310, 950, (320, 960), "95f96284c888e8ca967ef82fca92fdc9fd283a878fb4c9ac969e32864beae9d1")]),
        (Orientation::ReversePortrait, [((60, 40), 0, 0, (320, 960), "18f32c3ec6af26782247ec8a8d340f8d91d0ecfb28b2de888647a98417eaf9bf"), ((50, 70), 10, 20, (320, 960), "d5fa49eb8a160525bd99e93f0722660ef07d9fb6c9b680792150cb14869e0ef9"), ((350, 25), 0, 5, (320, 960), "fae216ead3a387f6c7642b05983ec771a54989f5ae498c3427acffd5d0eaa67d"), ((30, 30), 310, 950, (320, 960), "2d8a8288ee8fb9810ecd1aee34d41f98a852c3ffbcf1be48811c60a007abab7c")]),
        (Orientation::Landscape, [((60, 40), 0, 0, (320, 960), "ee2924681e1fcf9774867e90ccaad5107c6345543171738e9ab5e07875d7c402"), ((50, 70), 10, 20, (320, 960), "39eecbf6a8ee561a65a69ca19883f986cf45923e6ff66b032ffb2be2b04c7486"), ((990, 25), 0, 5, (320, 960), "1854e28cbd2a706064d1b57bf82cd3d882cfe34c88b27e313e03ae20a86dce59"), ((30, 30), 950, 310, (320, 960), "1ffd25416c47b3ca771c258a19d749cbf3e7f7672b281d2eccec0d94f69db289")]),
        (Orientation::ReverseLandscape, [((60, 40), 0, 0, (320, 960), "f6f8e09c42de53b0cd60b91505a5e6b6716672d2d3dc8bd7aae5696e93af8f16"), ((50, 70), 10, 20, (320, 960), "8b9340fc59d8b0c9c82790db08d658607cb7479fbf4970502c3f49736187d20b"), ((990, 25), 0, 5, (320, 960), "e8807cc1b765ba382ee0180d461636c045c73886cf1aca6f748f7f7d09e397b6"), ((30, 30), 950, 310, (320, 960), "1a237536080efe9f82aabc94aea0283007d1edaa8d11faa1ca3fc0b863d66c69")]),
    ];
    for (orientation, steps) in cases {
        let size = if orientation.is_landscape() { (display_size.1, display_size.0) } else { display_size };
        let mut state = RgbaImage::new(size.0, size.1);
        for ((image_size, x, y, frame_size, hash), step) in steps.iter().zip(0..) {
            let image = gradient(image_size.0, image_size.1);
            let frame = compose_frame(&mut state, &image, *x, *y, orientation, size);
            assert_eq!((frame.width(), frame.height()), *frame_size, "{orientation:?} step {step}");
            assert_eq!(sha(frame.as_raw()), *hash, "{orientation:?} step {step}");
        }
    }
}

#[test]
fn brightness_conversion_matches_python() {
    assert_eq!(convert_brightness(0).unwrap(), 0);
    assert_eq!(convert_brightness(1).unwrap(), 1);
    assert_eq!(convert_brightness(25).unwrap(), 25);
    assert_eq!(convert_brightness(37).unwrap(), 37);
    assert_eq!(convert_brightness(50).unwrap(), 51);
    assert_eq!(convert_brightness(99).unwrap(), 100);
    assert_eq!(convert_brightness(100).unwrap(), 102);
    assert!(convert_brightness(101).is_err());
}

#[test]
fn product_sizes() {
    assert_eq!(product_size(0x0088), Some((480, 1920)));
    assert_eq!(product_size(0x0123), Some((720, 1920)));
    assert_eq!(product_size(0x0001), None);
    assert_eq!(PRODUCT_IDS.len(), 7);
}

#[test]
fn response_ok_matches_python() {
    assert!(!response_ok(None));
    assert!(!response_ok(Some(&[])));
    assert!(response_ok(Some(&[0, 0xc8])));
    assert!(response_ok(Some(&[0, 0, 0, 0, 0, 0, 0, 0, 0xc8])));
    assert!(!response_ok(Some(&[0, 1, 2])));
}

#[test]
fn png_round_trips() {
    let mut image = RgbaImage::new(48, 32);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = image::Rgba([(x * 5) as u8, (y * 7) as u8, (x + y) as u8, if x % 2 == 0 { 255 } else { 0 }]);
    }
    let png = encode_png(&image).unwrap();
    assert_eq!(&png[..8], &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png).unwrap().to_rgba8();
    assert_eq!(decoded, image);
}

#[test]
fn jpeg_respects_limit() {
    let image = RgbaImage::from_fn(128, 128, |x, y| image::Rgba([(x * 2) as u8, (y * 2) as u8, ((x * y) % 256) as u8, 255]));
    let unlimited = encode_jpeg_under_limit(&image, usize::MAX, 90).unwrap();
    assert_eq!(&unlimited[..2], &[0xff, 0xd8]);
    let limit = unlimited.len() / 2;
    let limited = encode_jpeg_under_limit(&image, limit, 90).unwrap();
    assert!(limited.len() <= limit);
    assert!(encode_jpeg_under_limit(&image, 10, 90).is_err());
}

#[test]
fn clear_png_is_valid_header() {
    let png = clear_image_png();
    assert_eq!(&png[..8], &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    assert_eq!(&png[png.len() - 8..], &[0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82]);
}
