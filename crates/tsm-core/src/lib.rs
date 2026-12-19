// SPDX-License-Identifier: GPL-3.0-or-later

pub mod color;
pub mod config;
pub mod config_file;
pub mod http;
pub mod launch;
pub mod logging;
pub mod paths;
pub mod theme;

pub use color::{parse_color, Rgb};
pub use config::{AppConfig, DisplayRevision, HwSensors};
pub use theme::{Orientation, Theme};
