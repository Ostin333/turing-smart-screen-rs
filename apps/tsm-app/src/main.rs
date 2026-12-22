// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use tsm_core::launch::{CHECK_THEME_FLAG, Mode};

fn main() -> ExitCode {
    match Mode::from_args(std::env::args_os().skip(1)) {
        Mode::Monitor => tsm_main::run_monitor(),
        Mode::Settings => {
            tsm_configure::run_settings();
            ExitCode::SUCCESS
        }
        Mode::ThemeEditor => {
            tsm_theme_editor::run_theme_editor();
            ExitCode::SUCCESS
        }
        Mode::CheckTheme => {
            let arguments: Vec<String> = std::env::args().skip_while(|arg| arg != CHECK_THEME_FLAG).skip(1).collect();
            if tsm_monitor::theme_package::run_check(&arguments) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
    }
}
