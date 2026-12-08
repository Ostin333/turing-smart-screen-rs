// SPDX-License-Identifier: GPL-3.0-or-later

use tsm_core::HwSensors;
use tsm_sensors::{cpu_count, create, list_fans, network_interfaces, uptime_seconds};

#[test]
fn static_values_match_python_stub() {
    let sensors = create(HwSensors::Static);
    assert_eq!(sensors.cpu_percentage(0.0), 50.0);
    assert_eq!(sensors.cpu_frequency(), 2400.0);
    assert_eq!(sensors.cpu_temperature(), 67.3);
    assert_eq!(sensors.gpu_fps(), 120);
    assert_eq!(sensors.gpu_frequency(), 1500.0);
    let gpu = sensors.gpu_stats();
    assert_eq!(gpu.memory_used_mb, 16384.0);
    assert_eq!(gpu.memory_total_mb, 32768.0);
    assert_eq!(sensors.memory_virtual_used(), 32_000_000_000);
    assert_eq!(sensors.memory_virtual_free(), 32_000_000_000);
    assert_eq!(sensors.disk_used(), 500_000_000_000);
    assert_eq!(sensors.disk_free(), 500_000_000_000);
    assert_eq!(sensors.disk_io().read_rate, 1_061_000_000);
    let net = sensors.net_stats("eth0", 1.0);
    assert_eq!(net.upload_rate, 1_061_000_000);
    assert_eq!(net.downloaded, 1_061_000_000);
}

#[test]
fn random_values_stay_in_range() {
    let sensors = create(HwSensors::Stub);
    for _ in 0..100 {
        assert!((0.0..100.0).contains(&sensors.cpu_percentage(0.0)));
        assert!((20..=120).contains(&sensors.gpu_fps()));
        assert_eq!(sensors.gpu_stats().memory_total_mb, 16000.0);
        assert!(sensors.net_stats("x", 1.0).upload_rate >= 1_000_000);
    }
}

#[test]
fn native_basics_are_sane() {
    let sensors = create(HwSensors::Auto);
    let percent = sensors.memory_virtual_percent();
    assert!((0.0..=100.0).contains(&percent));
    assert!(sensors.memory_virtual_used() > 0);
    assert!(sensors.memory_virtual_free() > 0);
    assert!(sensors.disk_free() > 0);
    assert!(cpu_count() > 0);
    assert!(uptime_seconds() > 0);
    assert_eq!(sensors.gpu_fps(), -1);
    assert_eq!(sensors.net_stats("", 1.0).uploaded, 0);
}

#[test]
#[ignore]
fn print_native_readings() {
    let sensors = create(HwSensors::Auto);
    println!("cpu_count = {}", cpu_count());
    println!("uptime_seconds = {}", uptime_seconds());
    println!("cpu_percentage(1.0) = {}", sensors.cpu_percentage(1.0));
    println!("cpu_frequency = {}", sensors.cpu_frequency());
    println!("cpu_load = {:?}", sensors.cpu_load());
    println!("cpu_temperature = {}", sensors.cpu_temperature());
    println!("cpu_fan_percent = {}", sensors.cpu_fan_percent("AUTO"));
    println!("gpu_is_available = {}", sensors.gpu_is_available());
    println!("gpu_stats = {:?}", sensors.gpu_stats());
    println!("gpu_fps = {}", sensors.gpu_fps());
    println!("gpu_fan_percent = {}", sensors.gpu_fan_percent());
    println!("gpu_frequency = {}", sensors.gpu_frequency());
    println!("memory_swap_percent = {}", sensors.memory_swap_percent());
    println!(
        "memory_virtual_percent = {}",
        sensors.memory_virtual_percent()
    );
    println!("memory_virtual_used = {}", sensors.memory_virtual_used());
    println!("memory_virtual_free = {}", sensors.memory_virtual_free());
    println!("disk_usage_percent = {}", sensors.disk_usage_percent());
    println!("disk_used = {}", sensors.disk_used());
    println!("disk_free = {}", sensors.disk_free());
    sensors.disk_io();
    let scratch = std::env::temp_dir().join("tsm-disk-io-probe.bin");
    std::fs::write(&scratch, vec![7u8; 64 * 1024 * 1024]).unwrap();
    std::fs::OpenOptions::new().write(true).open(&scratch).unwrap().sync_all().unwrap();
    std::thread::sleep(std::time::Duration::from_secs(1));
    println!("disk_io = {:?}", sensors.disk_io());
    std::fs::remove_file(&scratch).unwrap();
    let interfaces = network_interfaces();
    println!("network_interfaces = {interfaces:?}");
    for name in &interfaces {
        sensors.net_stats(name, 1.0);
    }
    std::thread::sleep(std::time::Duration::from_secs(1));
    for name in &interfaces {
        let stats = sensors.net_stats(name, 1.0);
        if stats.downloaded > 0 {
            println!("net_stats[{name}] = {stats:?}");
        }
    }
    println!("fans = {:?}", list_fans());
}
