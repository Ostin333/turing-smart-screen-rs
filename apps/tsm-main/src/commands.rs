// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::VecDeque;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Settings,
    ThemeEditor,
    Exit,
}

static QUEUE: Mutex<VecDeque<Command>> = Mutex::new(VecDeque::new());

pub fn send(command: Command) {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push_back(command);
    crate::platform::wake();
}

pub fn drain() -> Vec<Command> {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect()
}

pub fn install_signal_handlers() {
    let installed = ctrlc::set_handler(|| {
        tracing::info!("Caught termination signal, exiting");
        send(Command::Exit);
    });
    if let Err(error) = installed {
        tracing::warn!("Cannot install signal handler: {error}");
    }
}
