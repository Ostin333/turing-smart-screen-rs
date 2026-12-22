// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result};

pub const SETTINGS_FLAG: &str = "--settings";
pub const THEME_EDITOR_FLAG: &str = "--theme-editor";
pub const CHECK_THEME_FLAG: &str = "--check-theme";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Monitor,
    Settings,
    ThemeEditor,
    CheckTheme,
}

impl Mode {
    pub fn from_args<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut mode = Mode::Monitor;
        for arg in args {
            let arg = arg.as_ref();
            if arg == SETTINGS_FLAG {
                mode = Mode::Settings;
            } else if arg == THEME_EDITOR_FLAG {
                mode = Mode::ThemeEditor;
            } else if arg == CHECK_THEME_FLAG {
                return Mode::CheckTheme;
            }
        }
        mode
    }

    pub fn flag(self) -> Option<&'static str> {
        match self {
            Mode::Monitor => None,
            Mode::Settings => Some(SETTINGS_FLAG),
            Mode::ThemeEditor => Some(THEME_EDITOR_FLAG),
            Mode::CheckTheme => Some(CHECK_THEME_FLAG),
        }
    }
}

pub fn app_executable() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| crate::paths::program_dir().join(executable_file_name()))
}

pub fn executable_file_name() -> String {
    format!("TuringSystemMonitor{}", std::env::consts::EXE_SUFFIX)
}

pub fn spawn(mode: Mode) -> Result<()> {
    spawn_with(mode, &[])
}

pub fn spawn_with(mode: Mode, arguments: &[&str]) -> Result<()> {
    let executable = app_executable();
    let mut command = Command::new(&executable);
    command.current_dir(crate::paths::program_dir());
    if let Some(flag) = mode.flag() {
        command.arg(flag);
    }
    command.args(arguments);
    command
        .spawn()
        .with_context(|| format!("Cannot start {}", executable.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_mode_from_flags() {
        assert_eq!(Mode::from_args(["app"]), Mode::Monitor);
        assert_eq!(Mode::from_args(["app", "-t", "3"]), Mode::Monitor);
        assert_eq!(Mode::from_args(["app", "--settings", "--page", "theme"]), Mode::Settings);
        assert_eq!(Mode::from_args(["app", "--theme-editor", "tm-landscape"]), Mode::ThemeEditor);
        assert_eq!(Mode::from_args(["app", "--check-theme", "Cactus"]), Mode::CheckTheme);
    }
}
