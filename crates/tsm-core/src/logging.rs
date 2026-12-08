// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};

pub fn init() -> Option<WorkerGuard> {
    let filter = EnvFilter::try_from_env("TSM_LOG").unwrap_or_else(|_| EnvFilter::new("debug"));
    let timer = ChronoLocal::new("%d.%m.%Y %H:%M:%S".into());
    let console = fmt::layer().with_timer(timer.clone()).with_target(false);

    let log_path = crate::paths::log_file();
    let file = RotatingLog::open(log_path.clone());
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

const MAX_LOG_BYTES: u64 = 1024 * 1024;

struct RotatingLog {
    path: PathBuf,
    file: File,
    written: u64,
}

impl RotatingLog {
    fn open(path: PathBuf) -> std::io::Result<Self> {
        let file = open_append(&path)?;
        let written = file.metadata()?.len();
        let mut log = Self { path, file, written };
        if log.written >= MAX_LOG_BYTES {
            log.rotate()?;
        }
        Ok(log)
    }

    fn rotate(&mut self) -> std::io::Result<()> {
        let backup = self.path.with_extension("log.1");
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(&self.path, &backup)?;
        self.file = open_append(&self.path)?;
        self.written = 0;
        Ok(())
    }
}

fn open_append(path: &Path) -> std::io::Result<File> {
    std::fs::OpenOptions::new().create(true).append(true).open(path)
}

impl Write for RotatingLog {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.written >= MAX_LOG_BYTES && self.rotate().is_err() {
            self.written = 0;
        }
        let count = self.file.write(buffer)?;
        self.written += count as u64;
        Ok(count)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}