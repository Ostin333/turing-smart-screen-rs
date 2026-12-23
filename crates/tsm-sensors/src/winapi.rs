// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::c_void;

use windows::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_SUCCESS, FILETIME};
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_PREFIX, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::Networking::WinSock::AF_UNSPEC;
use windows::Win32::System::ProcessStatus::{ENUM_PAGE_FILE_INFORMATION, EnumPageFilesW};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{BOOL, PCWSTR};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CpuTimes {
    idle: u64,
    total: u64,
}

impl CpuTimes {
    pub fn now() -> Option<Self> {
        let (mut idle, mut kernel_with_idle, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel_with_idle), Some(&mut user)) }.ok()?;
        let ticks = |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
        Some(Self { idle: ticks(idle), total: ticks(kernel_with_idle) + ticks(user) })
    }

    pub fn busy_percent_since(self, earlier: Self) -> Option<f64> {
        let total = self.total.checked_sub(earlier.total).filter(|total| *total > 0)?;
        let idle = self.idle.saturating_sub(earlier.idle).min(total);
        Some((total - idle) as f64 / total as f64 * 100.0)
    }
}

#[derive(Default)]
struct PageFileTotals {
    total: u64,
    in_use: u64,
}

unsafe extern "system" fn accumulate_page_file(
    context: *mut c_void,
    info: *mut ENUM_PAGE_FILE_INFORMATION,
    _name: PCWSTR,
) -> BOOL {
    unsafe {
        let totals = &mut *(context as *mut PageFileTotals);
        let info = &*info;
        totals.total += info.TotalSize as u64;
        totals.in_use += info.TotalInUse as u64;
    }
    BOOL(1)
}

pub fn swap_usage_percent() -> Option<f64> {
    let mut totals = PageFileTotals::default();
    unsafe {
        EnumPageFilesW(
            Some(accumulate_page_file),
            &mut totals as *mut PageFileTotals as *mut c_void,
        )
        .ok()?;
    }
    if totals.total == 0 {
        return Some(0.0);
    }
    Some(totals.in_use as f64 / totals.total as f64 * 100.0)
}

pub fn adapter_names() -> Vec<String> {
    let mut size = 15_000u32;
    let mut buffer: Vec<u64> = Vec::new();
    for _ in 0..4 {
        buffer.resize((size as usize).div_ceil(8), 0);
        let head = buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH;
        let status = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_UNSPEC.0),
                GAA_FLAG_INCLUDE_PREFIX,
                None,
                Some(head),
                &mut size,
            )
        };
        if status == ERROR_BUFFER_OVERFLOW.0 {
            continue;
        }
        if status != ERROR_SUCCESS.0 {
            return Vec::new();
        }
        let mut names = Vec::new();
        let mut current = head;
        while !current.is_null() {
            let adapter = unsafe { &*current };
            if !adapter.FriendlyName.is_null()
                && let Ok(name) = unsafe { adapter.FriendlyName.to_string() }
            {
                names.push(name);
            }
            current = adapter.Next;
        }
        return names;
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_percent_is_the_share_of_time_not_idle() {
        let earlier = CpuTimes { idle: 100, total: 200 };
        assert_eq!(CpuTimes { idle: 175, total: 300 }.busy_percent_since(earlier), Some(25.0));
        assert_eq!(CpuTimes { idle: 100, total: 300 }.busy_percent_since(earlier), Some(100.0));
        assert_eq!(earlier.busy_percent_since(earlier), None);
    }

    #[test]
    fn busy_processor_is_measured_without_performance_counters() {
        let earlier = CpuTimes::now().unwrap();
        let started = std::time::Instant::now();
        while started.elapsed() < std::time::Duration::from_millis(300) {
            std::hint::spin_loop();
        }
        let percent = CpuTimes::now().unwrap().busy_percent_since(earlier).unwrap();
        assert!(percent > 0.0 && percent <= 100.0, "{percent}");
    }
}
