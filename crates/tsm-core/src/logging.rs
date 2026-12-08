// SPDX-License-Identifier: GPL-3.0-or-later

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};

pub fn init() -> Option<WorkerGuard> {
    let filter = EnvFilter::try_from_env("TSM_LOG").unwrap_or_else(|_| EnvFilter::new("debug"));
    let timer = ChronoLocal::new("%d.%m.%Y %H:%M:%S".into());
    let console = fmt::layer().with_timer(timer.clone()).with_target(false);

    let log_path = crate::paths::log_file();
    let file = std::fs::OpenOptions::new().create(true).append(true).open(&log_path);
    match file {
        Ok(file) => {
            let (writer, guard) = tracing_appender::non_blocking(file);
            let file_layer = fmt::layer()
                .with_timer(timer)
                .with_target(false)
                .with_ansi(false)
                .with_writer(writer);
            tracing_subscriber::registry().with(filter).with(console).with(file_layer).init();
            Some(guard)
        }
        Err(error) => {
            tracing_subscriber::registry().with(filter).with(console).init();
            tracing::warn!("Cannot open log file {}: {error}", log_path.display());
            None
        }
    }
}
