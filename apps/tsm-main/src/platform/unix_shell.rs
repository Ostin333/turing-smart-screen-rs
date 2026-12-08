// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use anyhow::Result;
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};

use crate::app::App;
use crate::tray;

static PROXY: OnceLock<EventLoopProxy<()>> = OnceLock::new();

pub fn wake() {
    if let Some(proxy) = PROXY.get() {
        let _ = proxy.send_event(());
    }
}

pub fn run(app: Arc<App>) -> Result<()> {
    let mut event_loop = EventLoopBuilder::<()>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let _ = PROXY.set(event_loop.create_proxy());
    let mut tray_icon = None;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => tray_icon = tray::create(),
            Event::UserEvent(()) => {
                if super::handle_commands(&app) {
                    app.clean_stop();
                    tray_icon = None;
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    })
}
