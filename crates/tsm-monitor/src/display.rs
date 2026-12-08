// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::{Context, Result};
use tsm_core::theme::ValueExt;
use tsm_core::{AppConfig, DisplayRevision, Theme};
use tsm_lcd::Lcd;
use tsm_lcd::drivers::rev_a::RevA;
use tsm_lcd::drivers::rev_b::RevB;
use tsm_lcd::drivers::rev_c::RevC;
use tsm_lcd::drivers::rev_d::RevD;
use tsm_lcd::drivers::simulated::Simulated;
use tsm_lcd::drivers::turing_usb::TuringUsb;
use tsm_lcd::drivers::weact_a::WeActA;
use tsm_lcd::drivers::weact_b::WeActB;

use crate::themed::text_from_theme;

const DEFAULT_LED_COLOR: (u8, u8, u8) = (255, 255, 255);

pub fn create_lcd(config: &AppConfig, theme: &Theme) -> Result<Lcd> {
    if !theme.has_valid_display_size() {
        tracing::warn!(
            "Cannot find valid DISPLAY_SIZE property in selected theme {}, defaulting to {}",
            config.config.theme,
            tsm_core::theme::DEFAULT_DISPLAY_SIZE
        );
    }
    let size = theme.size_pixels();
    let port = config.config.com_port.as_str();
    let comm: Box<dyn tsm_lcd::LcdComm> = match config.display.revision {
        DisplayRevision::A => Box::new(RevA::new(port, size)?),
        DisplayRevision::B => Box::new(RevB::new(port, size)?),
        DisplayRevision::C => Box::new(RevC::new(port, size)?),
        DisplayRevision::D => Box::new(RevD::new(port, size)?),
        DisplayRevision::TuringUsb => Box::new(TuringUsb::new(port, size)?),
        DisplayRevision::WeActA => Box::new(WeActA::new(port, size)?),
        DisplayRevision::WeActB => Box::new(WeActB::new(port, size)?),
        DisplayRevision::Simulated => Box::new(Simulated::new(size)?),
    };
    Ok(Lcd::new(comm))
}

pub fn initialize_display(lcd: &mut Lcd, config: &AppConfig, theme: &Theme) -> Result<()> {
    if config.display.reset_on_startup {
        lcd.comm().reset().context("Cannot reset display")?;
    } else {
        tracing::debug!("RESET_ON_STARTUP is false: display will not be reset");
    }
    lcd.comm().initialize_comm().context("Cannot initialize display communication")?;
    turn_on(lcd, config, theme)?;
    lcd.comm()
        .set_orientation(theme.orientation(config.display.display_reverse))
        .context("Cannot set display orientation")?;
    check_display_size(lcd, theme);
    Ok(())
}

pub fn turn_on(lcd: &mut Lcd, config: &AppConfig, theme: &Theme) -> Result<()> {
    lcd.comm().screen_on()?;
    lcd.comm().set_brightness(config.display.brightness)?;
    lcd.comm().set_backplate_led_color(theme.rgb_led().unwrap_or(DEFAULT_LED_COLOR))?;
    Ok(())
}

pub fn turn_off(lcd: &mut Lcd) -> Result<()> {
    lcd.comm().screen_off()?;
    lcd.comm().set_backplate_led_color((0, 0, 0))?;
    Ok(())
}

pub fn check_display_size(lcd: &Lcd, theme: &Theme) -> bool {
    let (theme_width, theme_height) = theme.size_pixels();
    let expected = if lcd.orientation().is_landscape() {
        (theme_height, theme_width)
    } else {
        (theme_width, theme_height)
    };
    let actual = (lcd.width(), lcd.height());
    if actual == expected {
        return true;
    }
    tracing::warn!(
        "Theme {} is made for a {}x{} display but the connected display is {}x{}",
        theme.name,
        expected.0,
        expected.1,
        actual.0,
        actual.1
    );
    false
}

pub fn display_static_images(lcd: &mut Lcd, theme: &Theme) -> Result<()> {
    let Some(images) = theme.data["static_images"].as_mapping() else {
        return Ok(());
    };
    for (name, image) in images {
        tracing::debug!("Drawing Image: {}", name.as_str().unwrap_or("?"));
        let Some(path) = image["PATH"].as_str() else {
            continue;
        };
        lcd.display_bitmap(
            &theme.file(path),
            image["X"].i64_or(0) as i32,
            image["Y"].i64_or(0) as i32,
            image["WIDTH"].i64_or(0).max(0) as u32,
            image["HEIGHT"].i64_or(0).max(0) as u32,
        )?;
    }
    Ok(())
}

pub fn display_static_text(lcd: &mut Lcd, theme: &Theme) -> Result<()> {
    let Some(texts) = theme.data["static_text"].as_mapping() else {
        return Ok(());
    };
    for (name, entry) in texts {
        tracing::debug!("Drawing Text: {}", name.as_str().unwrap_or("?"));
        let text = entry["TEXT"].as_str().unwrap_or_default().to_owned();
        lcd.display_text(&text_from_theme(theme, entry, text))?;
    }
    Ok(())
}
