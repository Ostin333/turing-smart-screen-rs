// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Arc;

use anyhow::{Context, Result};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::commands::{self, Command};

const TITLE: &str = "Turing System Monitor";
const ICON_PATH: &str = "icons/monitor-icon-17865/64.png";

fn load_icon() -> Result<Icon> {
    let path = tsm_core::paths::res_dir().join(ICON_PATH);
    let image = image::open(&path)
        .with_context(|| format!("Cannot read tray icon {}", path.display()))?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Icon::from_rgba(image.into_raw(), width, height).context("Invalid tray icon")
}

pub fn create() -> Option<TrayIcon> {
    match build() {
        Ok(tray) => {
            tracing::info!("Tray icon has been displayed");
            Some(tray)
        }
        Err(error) => {
            tracing::warn!("Tray icon is not supported on your platform: {error:#}");
            None
        }
    }
}

fn build() -> Result<TrayIcon> {
    let settings = MenuItem::new("Settings", true, None);
    let theme_editor = MenuItem::new("Theme editor", true, None);
    let exit = MenuItem::new("Exit", true, None);
    let menu = Menu::new();
    menu.append_items(&[&settings, &theme_editor, &PredefinedMenuItem::separator(), &exit])
        .context("Cannot build tray menu")?;
    let settings_id: MenuId = settings.id().clone();
    let theme_editor_id: MenuId = theme_editor.id().clone();
    let exit_id: MenuId = exit.id().clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if event.id == settings_id {
            tracing::info!("Settings from tray icon");
            commands::send(Command::Settings);
        } else if event.id == theme_editor_id {
            tracing::info!("Theme editor from tray icon");
            commands::send(Command::ThemeEditor);
        } else if event.id == exit_id {
            tracing::info!("Exit from tray icon");
            commands::send(Command::Exit);
        }
    })));
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(TITLE)
        .with_icon(load_icon()?)
        .build()
        .context("Cannot create tray icon")
}
