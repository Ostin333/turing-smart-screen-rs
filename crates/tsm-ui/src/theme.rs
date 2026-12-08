// SPDX-License-Identifier: GPL-3.0-or-later

use std::rc::Rc;

use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};
use gpui_kit::{App, Global, Window};
use serde_json::{json, Map, Value};

use crate::tokens::{radius, typography, Palette, Rgba};

#[derive(Debug, Clone, Copy)]
pub struct FluentTheme {
    pub light: Palette,
    pub dark: Palette,
}

impl Global for FluentTheme {}

impl FluentTheme {
    pub fn from_accent(accent: Rgba) -> Self {
        Self { light: Palette::light(accent), dark: Palette::dark(accent) }
    }

    pub fn palette(&self, dark: bool) -> &Palette {
        if dark { &self.dark } else { &self.light }
    }
}

pub fn palette(cx: &App) -> Palette {
    let dark = Theme::global(cx).mode.is_dark();
    *cx.global::<FluentTheme>().palette(dark)
}

pub fn install(cx: &mut App) {
    let fluent = FluentTheme::from_accent(crate::tokens::system_accent());
    let light = Rc::new(theme_config(&fluent.light));
    let dark = Rc::new(theme_config(&fluent.dark));
    cx.set_global(fluent);
    Theme::update(cx, |theme| {
        theme.light_theme = light;
        theme.dark_theme = dark;
    });
    Theme::sync_system_appearance(None, cx);
}

pub fn follow_system_appearance(window: &mut Window, cx: &mut App) {
    Theme::sync_system_appearance(Some(window), cx);
}

fn theme_config(palette: &Palette) -> ThemeConfig {
    let config = json!({
        "is_default": false,
        "name": if palette.dark { "Fluent Dark" } else { "Fluent Light" },
        "mode": if palette.dark { "dark" } else { "light" },
        "font_size": typography::BODY.size,
        "font_family": typography::font_family(),
        "mono_font_family": typography::mono_font_family(),
        "mono_font_size": typography::BODY.size,
        "radius": radius::CONTROL as usize,
        "radius_lg": radius::OVERLAY as usize,
        "window_radius": radius::OVERLAY as usize,
        "shadow": true,
        "colors": Value::Object(colors(palette)),
    });
    serde_json::from_value(config).expect("Fluent theme configuration matches the gpui-kit schema")
}

fn colors(p: &Palette) -> Map<String, Value> {
    let solid_card = p.card.over(p.window);
    let solid_control = p.control.over(p.window);
    let solid_hover = p.control_hover.over(p.window);
    let solid_pressed = p.control_pressed.over(p.window);
    let entries: Vec<(&str, Rgba)> = vec![
        ("background", p.window),
        ("foreground", p.text_primary),
        ("border", p.control_stroke),
        ("window.border", p.card_stroke),
        ("overlay", p.shadow),
        ("caret", p.text_primary),
        ("ring", p.accent),
        ("selection.background", p.accent.with_alpha(0x66)),
        ("accent.background", p.subtle_hover),
        ("accent.foreground", p.text_primary),
        ("muted.background", p.subtle_hover),
        ("muted.foreground", p.text_secondary),
        ("primary.background", p.accent),
        ("primary.hover.background", p.accent_hover),
        ("primary.active.background", p.accent_pressed),
        ("primary.foreground", p.text_on_accent),
        ("secondary.background", solid_control),
        ("secondary.hover.background", solid_hover),
        ("secondary.active.background", solid_pressed),
        ("secondary.foreground", p.text_primary),
        ("danger.background", p.critical),
        ("danger.foreground", if p.dark { crate::tokens::BLACK } else { crate::tokens::WHITE }),
        ("warning.background", p.caution),
        ("warning.foreground", if p.dark { crate::tokens::BLACK } else { crate::tokens::WHITE }),
        ("success.background", p.success),
        ("success.foreground", if p.dark { crate::tokens::BLACK } else { crate::tokens::WHITE }),
        ("info.background", p.attention),
        ("info.foreground", p.text_on_accent),
        ("input.border", p.control_stroke),
        ("link", p.accent_text),
        ("link.hover", p.accent_text.with_alpha(0xcc)),
        ("link.active", p.accent_text.with_alpha(0xa0)),
        ("popover.background", p.flyout),
        ("popover.foreground", p.text_primary),
        ("group_box.background", solid_card),
        ("group_box.foreground", p.text_primary),
        ("accordion.background", solid_card),
        ("list.background", p.window),
        ("list.hover.background", p.subtle_hover),
        ("list.active.background", p.subtle_hover),
        ("list.active.border", p.accent),
        ("list.even.background", p.window),
        ("list.head.background", p.window),
        ("list.highlight.foreground", p.accent_text),
        ("progress_bar.background", p.accent),
        ("slider.bar.background", p.accent),
        ("slider.thumb.background", if p.dark { Rgba::opaque(0x45, 0x45, 0x45) } else { crate::tokens::WHITE }),
        ("switch.background", p.control_strong_stroke),
        ("switch.thumb.background", if p.dark { crate::tokens::BLACK } else { crate::tokens::WHITE }),
        ("scrollbar.background", p.window.with_alpha(0)),
        ("scrollbar.thumb.background", p.scrollbar_thumb),
        ("scrollbar.thumb.hover.background", p.scrollbar_thumb_hover),
        ("sidebar.background", p.window),
        ("sidebar.foreground", p.text_primary),
        ("sidebar.border", p.window.with_alpha(0)),
        ("sidebar.accent.background", p.subtle_hover),
        ("sidebar.accent.foreground", p.text_primary),
        ("sidebar.primary.background", p.accent),
        ("sidebar.primary.foreground", p.text_on_accent),
        ("skeleton.background", p.subtle_hover),
        ("tab.background", p.window.with_alpha(0)),
        ("tab.active.background", solid_card),
        ("tab.active.foreground", p.text_primary),
        ("tab.foreground", p.text_secondary),
        ("tab_bar.background", p.window),
        ("tab_bar.segmented.background", p.subtle_hover),
        ("table.background", solid_card),
        ("table.even.background", solid_card),
        ("table.head.background", p.window),
        ("table.head.foreground", p.text_secondary),
        ("table.hover.background", p.subtle_hover),
        ("table.active.background", p.subtle_hover),
        ("table.active.border", p.accent),
        ("table.row.border", p.divider),
        ("title_bar.background", p.window),
        ("title_bar.border", p.window.with_alpha(0)),
        ("status_bar.background", p.window),
        ("status_bar.border", p.divider),
        ("drag_border", p.accent),
        ("drop_target.background", p.accent.with_alpha(0x40)),
        ("chart.1", p.accent),
        ("chart.2", p.accent.mix(crate::tokens::WHITE, 0.3)),
        ("chart.3", p.accent.mix(crate::tokens::BLACK, 0.2)),
        ("chart.4", p.success),
        ("chart.5", p.caution),
        ("chart.grid", p.divider),
        ("description_list_label.foreground", p.text_secondary),
    ];
    entries.into_iter().map(|(key, color)| (key.to_owned(), Value::String(color.hex()))).collect()
}

pub fn is_dark(cx: &App) -> bool {
    Theme::global(cx).mode == ThemeMode::Dark
}
