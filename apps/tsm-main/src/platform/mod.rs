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
use crate::commands::{self, Command};

pub(crate) fn handle_commands(app: &Arc<App>) -> bool {
    for command in commands::drain() {
        match command {
            Command::Configure => match app.launch_configure() {
                Ok(()) => return true,
                Err(error) => tracing::error!("{error:#}"),
            },
            Command::Exit => return true,
        }
    }
    false
}
