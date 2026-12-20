// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, MSGFLT_ALLOW, DestroyWindow, DispatchMessageW, GetMessageW, MSG, PostQuitMessage,
    PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, PostThreadMessageW, RegisterClassW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CLOSE,
    WM_DESTROY, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE, WNDCLASSW, CW_USEDEFAULT,
};
use windows::core::w;

use crate::app::App;
use crate::tray;

const WM_WAKE: u32 = WM_APP + 1;
const WTS_SESSION_LOCK: usize = 0x7;
const WTS_SESSION_UNLOCK: usize = 0x8;

static MAIN_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static APP: OnceLock<Arc<App>> = OnceLock::new();

pub fn wake() {
    let thread_id = MAIN_THREAD_ID.load(Ordering::SeqCst);
    if thread_id != 0 {
        unsafe {
            let _ = PostThreadMessageW(thread_id, WM_WAKE, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe extern "system" fn window_procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                tracing::info!("Program will now exit");
                if let Some(app) = APP.get() {
                    app.clean_stop();
                }
            }
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            if let Some(app) = APP.get() {
                match wparam.0 as u32 {
                    PBT_APMSUSPEND => app.suspend(),
                    PBT_APMRESUMEAUTOMATIC => app.resume(),
                    _ => {}
                }
            }
            LRESULT(1)
        }
        WM_WTSSESSION_CHANGE => {
            if let Some(app) = APP.get() {
                match wparam.0 {
                    WTS_SESSION_LOCK => app.session_locked(),
                    WTS_SESSION_UNLOCK => app.session_unlocked(),
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            tracing::info!("Asked to stop by another process");
            if let Some(app) = APP.get() {
                app.clean_stop();
            }
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn create_event_window() -> Result<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None).context("Cannot get module handle")?;
        let class_name = w!("turingEventWndClass");
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_procedure),
            hInstance: instance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            anyhow::bail!("Cannot register event window class");
        }
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("turingEventWnd"),
            WINDOW_STYLE(0),
            0,
            0,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .context("Cannot create event window")
    }
}

pub fn run(app: Arc<App>) -> Result<()> {
    let _ = APP.set(Arc::clone(&app));
    MAIN_THREAD_ID.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
    match create_event_window() {
        Ok(window) => {
            if let Err(error) = unsafe { ChangeWindowMessageFilterEx(window, WM_CLOSE, MSGFLT_ALLOW, None) } {
                tracing::warn!("Settings will not be able to stop the monitor cleanly: {error}");
            }
            if let Err(error) = unsafe { WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) } {
                tracing::warn!("Cannot watch for the computer being locked: {error}");
            }
        }
        Err(error) => tracing::error!("Exception while creating event window: {error:#}"),
    }
    let tray_icon = tray::create();
    let mut message = MSG::default();
    loop {
        let status = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if status.0 <= 0 {
            break;
        }
        if message.hwnd.0.is_null() && message.message == WM_WAKE {
            if super::handle_commands(&app) {
                break;
            }
            continue;
        }
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    drop(tray_icon);
    Ok(())
}
