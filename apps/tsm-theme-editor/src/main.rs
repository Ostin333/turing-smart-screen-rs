// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor;
mod platform;
mod render;

use gpui_kit::{px, size, AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions};
use tsm_core::AppConfig;

const DEFAULT_CONFIG: &str = include_str!("../../../config.yaml");

fn main() {
    let _log_guard = tsm_core::logging::init();
    let config = AppConfig::load_default().unwrap_or_else(|error| {
        tracing::warn!("{error:#}, using the default configuration");
        AppConfig::parse(DEFAULT_CONFIG).expect("built-in configuration is valid")
    });
    let theme_name = std::env::args()
        .skip(1)
        .find(|arg| !arg.starts_with("--"))
        .unwrap_or_else(|| config.config.theme.clone());
    let open_in_editor = std::env::args().all(|arg| arg != "--no-open");
    tracing::debug!("Starting Theme Editor for {theme_name}");

    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        tsm_ui::install(cx);
        let bounds = Bounds::centered(None, size(px(1100.), px(820.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(720.), px(480.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Turing System Monitor theme editor".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| {
                let editor = editor::ThemeEditor::new(config, theme_name, window, cx);
                if open_in_editor {
                    editor.open_theme_file();
                }
                editor
            })
        })
        .detach_and_log_err(cx);
    });
}
