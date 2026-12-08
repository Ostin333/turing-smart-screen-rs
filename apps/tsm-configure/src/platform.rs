// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

const APP_NAME: &str = "TuringSystemMonitor";

pub fn monitor_executable() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    exe_dir.join(format!("main{}", std::env::consts::EXE_SUFFIX))
}

fn auto_launch() -> Result<AutoLaunch> {
    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(&monitor_executable().to_string_lossy())
        .build()
        .context("Cannot configure automatic start")
}

pub fn is_autostart_enabled() -> bool {
    auto_launch().and_then(|launcher| Ok(launcher.is_enabled()?)).unwrap_or(false)
}

pub fn set_autostart(enabled: bool) -> Result<()> {
    if enabled == is_autostart_enabled() {
        return Ok(());
    }
    let launcher = auto_launch()?;
    if enabled { launcher.enable()? } else { launcher.disable()? }
    Ok(())
}

pub fn stop_running_monitor() {
    let monitor = monitor_executable();
    let monitor = monitor.canonicalize().unwrap_or(monitor);
    let Ok(mut system) = System::new_with_specifics(RefreshKind::nothing()) else {
        return;
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::Always));
    let own_pid = sysinfo::get_current_pid().ok();
    let running: Vec<sysinfo::Pid> = system
        .processes()
        .iter()
        .filter(|(pid, _)| Some(**pid) != own_pid)
        .filter(|(_, process)| {
            process
                .exe()
                .map(|exe| exe.canonicalize().unwrap_or_else(|_| exe.to_path_buf()) == monitor)
                .unwrap_or(false)
        })
        .map(|(pid, process)| {
            process.kill();
            *pid
        })
        .collect();

    let deadline = Instant::now() + Duration::from_secs(5);
    while !running.is_empty() && Instant::now() < deadline {
        system.refresh_processes(ProcessesToUpdate::Some(&running), true);
        if running.iter().all(|pid| system.process(*pid).is_none()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn start_monitor() -> Result<()> {
    let executable = monitor_executable();
    Command::new(&executable)
        .current_dir(tsm_core::paths::program_dir())
        .spawn()
        .with_context(|| format!("Cannot start {}", executable.display()))?;
    Ok(())
}

pub fn open_folder(path: &Path) -> Result<()> {
    open::that_detached(path).with_context(|| format!("Cannot open {}", path.display()))
}

pub fn open_url(url: &str) {
    let _ = open::that_detached(url);
}

#[cfg(windows)]
pub fn is_admin() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

#[cfg(not(windows))]
pub fn is_admin() -> bool {
    true
}

pub fn version() -> String {
    std::fs::read_to_string(tsm_core::paths::program_dir().join("version.txt"))
        .map(|text| text.trim().to_owned())
        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_owned())
}
