// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(windows)]
mod windows_shell;
#[cfg(windows)]
pub use windows_shell::{run, wake};

#[cfg(not(windows))]
mod unix_shell;
#[cfg(not(windows))]
pub use unix_shell::{run, wake};

use std::sync::Arc;

use crate::app::App;
use tsm_core::launch::Mode;

use crate::commands::{self, Command};

pub(crate) fn handle_commands(app: &Arc<App>) -> bool {
    for command in commands::drain() {
        match command {
            Command::Settings => launch(app, Mode::Settings),
            Command::ThemeEditor => launch(app, Mode::ThemeEditor),
            Command::Exit => return true,
        }
    }
    false
}

fn launch(app: &App, mode: Mode) {
    if let Err(error) = app.launch(mode) {
        tracing::error!("{error:#}");
    }
}
