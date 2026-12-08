// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod model;
mod platform;

use gpui_kit::{px, size, AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions};

fn main() {
    let _log_guard = tsm_core::logging::init();
    let initial_page = initial_page_from_args();
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        tsm_ui::install(cx);
        let bounds = Bounds::centered(None, size(px(1080.), px(760.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(760.), px(520.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Turing System Monitor configuration".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |window, cx| cx.new(|cx| app::ConfigureWindow::new(initial_page, window, cx)))
            .detach_and_log_err(cx);
    });
}

fn initial_page_from_args() -> app::Page {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--page" {
            return args.next().and_then(|name| app::Page::from_name(&name)).unwrap_or(app::Page::Display);
        }
    }
    app::Page::Display
}
