// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};
use tsm_core::HwSensors;

const APP_NAME: &str = "TuringSystemMonitor";

pub fn monitor_executable() -> PathBuf {
    tsm_core::launch::app_executable()
}

pub fn needs_hardware_access(sensors: HwSensors) -> bool {
    cfg!(windows) && matches!(sensors, HwSensors::Lhm | HwSensors::Auto)
}

fn auto_launch() -> Result<AutoLaunch> {
    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(&monitor_executable().to_string_lossy())
        .build()
        .context("Cannot configure automatic start")
}

fn is_startup_entry_enabled() -> bool {
    auto_launch().and_then(|launcher| Ok(launcher.is_enabled()?)).unwrap_or(false)
}

fn set_startup_entry(enabled: bool) -> Result<()> {
    if !enabled && !is_startup_entry_enabled() {
        return Ok(());
    }
    let launcher = auto_launch()?;
    if enabled { launcher.enable()? } else { launcher.disable()? }
    Ok(())
}

pub fn is_autostart_enabled() -> bool {
    is_startup_entry_enabled() || elevated_task::exists()
}

pub fn set_autostart(enabled: bool, hardware_access: bool) -> Result<()> {
    let use_task = enabled && hardware_access;
    if use_task && !(elevated_task::exists() && elevated_task::starts(&monitor_executable())) {
        elevated_task::create(&monitor_executable(), tsm_core::paths::program_dir())?;
    }
    if !use_task && elevated_task::exists() {
        elevated_task::delete()?;
    }
    set_startup_entry(enabled && !use_task)
}

pub fn stop_running_monitor() {
    monitor_window::close_all_and_wait(Duration::from_secs(8));
    if elevated_task::exists() {
        elevated_task::end();
    }
    let Some(mut system) = process_snapshot() else {
        return;
    };
    let running = running_monitors(&system);
    for pid in &running {
        if let Some(process) = system.process(*pid) {
            process.kill();
        }
    }

    let deadline = Instant::now() + Duration::from_secs(5);
    while !running.is_empty() && Instant::now() < deadline {
        system.refresh_processes(ProcessesToUpdate::Some(&running), true);
        if running.iter().all(|pid| system.process(*pid).is_none()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn process_snapshot() -> Option<System> {
    let mut system = System::new_with_specifics(RefreshKind::nothing()).ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(sysinfo::UpdateKind::Always)
            .with_cmd(sysinfo::UpdateKind::Always),
    );
    Some(system)
}

fn running_monitors(system: &System) -> Vec<sysinfo::Pid> {
    let monitor = monitor_executable();
    let monitor = monitor.canonicalize().unwrap_or(monitor);
    let own_pid = sysinfo::get_current_pid().ok();
    system
        .processes()
        .iter()
        .filter(|(pid, _)| Some(**pid) != own_pid)
        .filter(|(_, process)| is_monitor_mode(process.cmd()))
        .filter(|(_, process)| {
            process
                .exe()
                .map(|exe| exe.canonicalize().unwrap_or_else(|_| exe.to_path_buf()) == monitor)
                .unwrap_or(false)
        })
        .map(|(pid, _)| *pid)
        .collect()
}

pub fn start_monitor_if_stopped() {
    let Some(system) = process_snapshot() else {
        return;
    };
    if !running_monitors(&system).is_empty() {
        return;
    }
    let started = if elevated_task::exists() {
        elevated_task::run()
    } else {
        tsm_core::launch::spawn(tsm_core::launch::Mode::Monitor)
    };
    match started {
        Ok(()) => tracing::info!("Started the system monitor"),
        Err(error) => tracing::warn!("{error:#}"),
    }
}

fn is_monitor_mode(arguments: &[std::ffi::OsString]) -> bool {
    tsm_core::launch::Mode::from_args(arguments) == tsm_core::launch::Mode::Monitor
}

pub fn start_monitor(hardware_access: bool) -> Result<()> {
    let executable = monitor_executable();
    let directory = tsm_core::paths::program_dir();
    if hardware_access && elevated_task::exists() {
        return elevated_task::run();
    }
    if hardware_access && !is_admin() {
        return elevation::run_as_admin(&executable, "", directory, false).map(|_| ());
    }
    Command::new(&executable)
        .current_dir(directory)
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

#[cfg(windows)]
mod elevated_task {
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    use anyhow::{Context, Result, bail};

    use super::elevation;

    const TASK_NAME: &str = "TuringSystemMonitor";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn schtasks(args: &[&str]) -> std::io::Result<std::process::ExitStatus> {
        Command::new("schtasks.exe")
            .args(args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
    }

    pub fn exists() -> bool {
        schtasks(&["/Query", "/TN", TASK_NAME]).is_ok_and(|status| status.success())
    }

    pub fn run() -> Result<()> {
        let status = schtasks(&["/Run", "/TN", TASK_NAME]).context("Cannot start the system monitor task")?;
        if !status.success() {
            bail!("Cannot start the system monitor task");
        }
        Ok(())
    }

    pub fn end() {
        let _ = schtasks(&["/End", "/TN", TASK_NAME]);
    }

    pub fn create(executable: &Path, directory: &Path) -> Result<()> {
        let user = format!(
            "{}\\{}",
            std::env::var("USERDOMAIN").unwrap_or_default(),
            std::env::var("USERNAME").unwrap_or_default()
        );
        let definition = task_definition(&user, executable, directory);
        let file = std::env::temp_dir().join(format!("tsm-task-{}.xml", std::process::id()));
        let mut bytes = vec![0xff, 0xfe];
        bytes.extend(definition.encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(&file, bytes).with_context(|| format!("Cannot write {}", file.display()))?;
        let arguments = format!("/Create /TN {TASK_NAME} /XML \"{}\" /F", file.display());
        let result = elevation::run_as_admin(Path::new("schtasks.exe"), &arguments, directory, true);
        let _ = std::fs::remove_file(&file);
        match result? {
            0 => Ok(()),
            code => bail!("Cannot create the automatic start task (error {code})"),
        }
    }

    pub fn starts(executable: &Path) -> bool {
        let Ok(output) = Command::new("schtasks.exe")
            .args(["/Query", "/TN", TASK_NAME, "/XML"])
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            return false;
        };
        let definition = decode_console_text(&output.stdout).to_lowercase();
        let command = format!("<command>{}</command>", xml_escape(&executable.display().to_string()).to_lowercase());
        definition.contains(&command)
    }

    fn decode_console_text(bytes: &[u8]) -> String {
        let looks_like_utf16 = bytes.len() >= 2 && bytes.iter().skip(1).step_by(2).filter(|byte| **byte == 0).count() > bytes.len() / 4;
        if looks_like_utf16 {
            let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&units)
        } else {
            String::from_utf8_lossy(bytes).into_owned()
        }
    }

    pub fn delete() -> Result<()> {
        let arguments = format!("/Delete /TN {TASK_NAME} /F");
        match elevation::run_as_admin(Path::new("schtasks.exe"), &arguments, Path::new("."), true)? {
            0 => Ok(()),
            code => bail!("Cannot remove the automatic start task (error {code})"),
        }
    }

    fn xml_escape(text: &str) -> String {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }

    pub fn task_definition(user: &str, executable: &Path, directory: &Path) -> String {
        let user = xml_escape(user);
        let command = xml_escape(&executable.display().to_string());
        let directory = xml_escape(&directory.display().to_string());
        format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts Turing System Monitor with access to hardware sensors</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId><Delay>PT5S</Delay></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{command}</Command><WorkingDirectory>{directory}</WorkingDirectory></Exec></Actions>
</Task>
"#
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn task_definition_escapes_paths_and_never_times_out() {
            let xml = task_definition(
                r"DESKTOP\Ostap",
                Path::new(r"C:\Apps\A & B\main.exe"),
                Path::new(r"C:\Apps\A & B"),
            );
            assert!(xml.contains(r"<Command>C:\Apps\A &amp; B\main.exe</Command>"));
            assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
            assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        }
    }
}

#[cfg(not(windows))]
mod elevated_task {
    use std::path::Path;

    use anyhow::Result;

    pub fn exists() -> bool {
        false
    }

    pub fn run() -> Result<()> {
        Ok(())
    }

    pub fn end() {}

    pub fn starts(_executable: &Path) -> bool {
        true
    }

    pub fn create(_executable: &Path, _directory: &Path) -> Result<()> {
        Ok(())
    }

    pub fn delete() -> Result<()> {
        Ok(())
    }
}

#[cfg(windows)]
mod elevation {
    use std::path::Path;

    use anyhow::{Result, bail};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{HSTRING, PCWSTR, w};

    pub fn run_as_admin(program: &Path, arguments: &str, directory: &Path, wait: bool) -> Result<u32> {
        let file = HSTRING::from(program.as_os_str());
        let parameters = HSTRING::from(arguments);
        let directory = HSTRING::from(directory.as_os_str());
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: w!("runas"),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(parameters.as_ptr()),
            lpDirectory: PCWSTR(directory.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        if let Err(error) = unsafe { ShellExecuteExW(&mut info) } {
            bail!("Administrator rights were not granted: {}", error.message());
        }
        let process = info.hProcess;
        if process.is_invalid() {
            return Ok(0);
        }
        let mut exit_code = 0;
        if wait {
            unsafe {
                WaitForSingleObject(process, INFINITE);
                let _ = GetExitCodeProcess(process, &mut exit_code);
            }
        }
        unsafe {
            let _ = CloseHandle(process);
        }
        Ok(exit_code)
    }
}

#[cfg(not(windows))]
mod elevation {
    use std::path::Path;

    use anyhow::{Result, bail};

    pub fn run_as_admin(_program: &Path, _arguments: &str, _directory: &Path, _wait: bool) -> Result<u32> {
        bail!("Administrator elevation is only supported on Windows")
    }
}

#[cfg(windows)]
mod monitor_window {
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, PostMessageW, WM_CLOSE};
    use windows::core::w;

    fn find_after(previous: Option<HWND>) -> Option<HWND> {
        unsafe { FindWindowExW(None, previous, w!("turingEventWndClass"), w!("turingEventWnd")) }.ok()
    }

    fn any_open() -> bool {
        find_after(None).is_some()
    }

    pub fn close_all_and_wait(timeout: Duration) {
        let mut previous = None;
        let mut asked = false;
        while let Some(window) = find_after(previous) {
            unsafe {
                asked |= PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok();
            }
            previous = Some(window);
        }
        if !asked {
            return;
        }
        tracing::info!("Asked the running monitor to stop");
        let deadline = Instant::now() + timeout;
        while any_open() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        if any_open() {
            tracing::warn!("The running monitor did not stop in {}s, ending it", timeout.as_secs());
        }
    }
}

#[cfg(not(windows))]
mod monitor_window {
    use std::time::Duration;

    pub fn close_all_and_wait(_timeout: Duration) {}
}
