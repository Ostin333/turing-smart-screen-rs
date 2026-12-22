// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static PROGRAM_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn program_dir() -> &'static Path {
    PROGRAM_DIR.get_or_init(find_program_dir)
}

fn find_program_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("TSM_PROGRAM_DIR") {
        return PathBuf::from(dir);
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    exe_dir
        .ancestors()
        .find(|dir| dir.join("res").join("themes").is_dir())
        .map(Path::to_path_buf)
        .unwrap_or(exe_dir)
}

pub fn res_dir() -> PathBuf {
    program_dir().join("res")
}

pub fn themes_dir() -> PathBuf {
    res_dir().join("themes")
}

pub fn user_themes_dir() -> PathBuf {
    program_dir().join("my-themes")
}

pub fn theme_dir(name: &str) -> PathBuf {
    let own = user_themes_dir().join(name);
    if own.join("theme.yaml").is_file() { own } else { themes_dir().join(name) }
}

pub fn fonts_dir() -> PathBuf {
    res_dir().join("fonts")
}

pub fn config_file() -> PathBuf {
    program_dir().join("config.yaml")
}

pub fn log_file() -> PathBuf {
    program_dir().join("log.log")
}
