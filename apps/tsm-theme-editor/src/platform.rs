// SPDX-License-Identifier: GPL-3.0-or-later

use gpui_kit::Window;

#[cfg(windows)]
pub fn set_always_on_top(window: &Window, on_top: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(win32.hwnd.get() as *mut core::ffi::c_void);
    let insert_after = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
    if let Err(error) =
        unsafe { SetWindowPos(hwnd, Some(insert_after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) }
    {
        tracing::warn!("Cannot change window stacking: {error}");
    }
}

#[cfg(not(windows))]
pub fn set_always_on_top(_window: &Window, _on_top: bool) {}

pub fn supports_always_on_top() -> bool {
    cfg!(windows)
}
