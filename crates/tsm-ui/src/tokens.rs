// SPDX-License-Identifier: GPL-3.0-or-later

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgba {
    pub const fn opaque(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b, 0xff)
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", self.0, self.1, self.2, self.3)
    }

    pub fn with_alpha(self, alpha: u8) -> Self {
        Self(self.0, self.1, self.2, alpha)
    }

    pub fn mix(self, other: Rgba, amount: f32) -> Self {
        let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u8;
        Self(blend(self.0, other.0), blend(self.1, other.1), blend(self.2, other.2), self.3)
    }

    pub fn over(self, background: Rgba) -> Self {
        let alpha = self.3 as f32 / 255.0;
        let blend = |top: u8, bottom: u8| (top as f32 * alpha + bottom as f32 * (1.0 - alpha)).round() as u8;
        Self(blend(self.0, background.0), blend(self.1, background.1), blend(self.2, background.2), 0xff)
    }
}

pub const WHITE: Rgba = Rgba::opaque(0xff, 0xff, 0xff);
pub const BLACK: Rgba = Rgba::opaque(0x00, 0x00, 0x00);
pub const DEFAULT_ACCENT: Rgba = Rgba::opaque(0x00, 0x78, 0xd4);

pub mod radius {
    pub const CONTROL: f32 = 4.0;
    pub const OVERLAY: f32 = 8.0;
    pub const CARD: f32 = 8.0;
}

pub mod spacing {
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 36.0;
    pub const CONTROL_HEIGHT: f32 = 32.0;
    pub const SETTINGS_CARD_MIN_HEIGHT: f32 = 68.0;
    pub const SETTINGS_CARD_GAP: f32 = 4.0;
    pub const NAV_PANE_WIDTH: f32 = 280.0;
    pub const NAV_ITEM_HEIGHT: f32 = 36.0;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub line_height: f32,
    pub semibold: bool,
}

pub mod typography {
    use super::TypeStyle;

    pub const CAPTION: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, semibold: false };
    pub const BODY: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, semibold: false };
    pub const BODY_STRONG: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, semibold: true };
    pub const BODY_LARGE: TypeStyle = TypeStyle { size: 18.0, line_height: 24.0, semibold: false };
    pub const SUBTITLE: TypeStyle = TypeStyle { size: 20.0, line_height: 28.0, semibold: true };
    pub const TITLE: TypeStyle = TypeStyle { size: 28.0, line_height: 36.0, semibold: true };
    pub const TITLE_LARGE: TypeStyle = TypeStyle { size: 40.0, line_height: 52.0, semibold: true };
    pub const DISPLAY: TypeStyle = TypeStyle { size: 68.0, line_height: 92.0, semibold: true };

    pub fn font_family() -> &'static str {
        if cfg!(target_os = "windows") {
            "Segoe UI Variable Text"
        } else if cfg!(target_os = "macos") {
            ".SystemUIFont"
        } else {
            "Cantarell"
        }
    }

    pub fn mono_font_family() -> &'static str {
        if cfg!(target_os = "windows") { "Cascadia Mono" } else { "monospace" }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub window: Rgba,
    pub layer: Rgba,
    pub card: Rgba,
    pub card_stroke: Rgba,
    pub control: Rgba,
    pub control_hover: Rgba,
    pub control_pressed: Rgba,
    pub control_stroke: Rgba,
    pub control_strong_stroke: Rgba,
    pub subtle_hover: Rgba,
    pub subtle_pressed: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_tertiary: Rgba,
    pub text_disabled: Rgba,
    pub text_on_accent: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_pressed: Rgba,
    pub accent_text: Rgba,
    pub flyout: Rgba,
    pub divider: Rgba,
    pub shadow: Rgba,
    pub critical: Rgba,
    pub critical_background: Rgba,
    pub caution: Rgba,
    pub caution_background: Rgba,
    pub success: Rgba,
    pub success_background: Rgba,
    pub attention: Rgba,
    pub attention_background: Rgba,
    pub scrollbar_thumb: Rgba,
    pub scrollbar_thumb_hover: Rgba,
}

impl Palette {
    pub fn light(system_accent: Rgba) -> Self {
        let accent = if system_accent == DEFAULT_ACCENT {
            Rgba::opaque(0x00, 0x67, 0xc0)
        } else {
            system_accent.mix(BLACK, 0.14)
        };
        Self {
            dark: false,
            window: Rgba::opaque(0xf3, 0xf3, 0xf3),
            layer: Rgba(0xff, 0xff, 0xff, 0x80),
            card: Rgba(0xff, 0xff, 0xff, 0xb3),
            card_stroke: Rgba(0x00, 0x00, 0x00, 0x0f),
            control: Rgba(0xff, 0xff, 0xff, 0xb3),
            control_hover: Rgba(0xf9, 0xf9, 0xf9, 0x80),
            control_pressed: Rgba(0xf9, 0xf9, 0xf9, 0x4d),
            control_stroke: Rgba(0x00, 0x00, 0x00, 0x0f),
            control_strong_stroke: Rgba(0x00, 0x00, 0x00, 0x72),
            subtle_hover: Rgba(0x00, 0x00, 0x00, 0x09),
            subtle_pressed: Rgba(0x00, 0x00, 0x00, 0x06),
            text_primary: Rgba(0x00, 0x00, 0x00, 0xe4),
            text_secondary: Rgba(0x00, 0x00, 0x00, 0x9e),
            text_tertiary: Rgba(0x00, 0x00, 0x00, 0x72),
            text_disabled: Rgba(0x00, 0x00, 0x00, 0x5c),
            text_on_accent: WHITE,
            accent,
            accent_hover: accent.with_alpha(0xe6),
            accent_pressed: accent.with_alpha(0xcc),
            accent_text: system_accent.mix(BLACK, 0.45),
            flyout: Rgba::opaque(0xf9, 0xf9, 0xf9),
            divider: Rgba(0x00, 0x00, 0x00, 0x0f),
            shadow: Rgba(0x00, 0x00, 0x00, 0x18),
            critical: Rgba::opaque(0xc4, 0x2b, 0x1c),
            critical_background: Rgba::opaque(0xfd, 0xe7, 0xe9),
            caution: Rgba::opaque(0x9d, 0x5d, 0x00),
            caution_background: Rgba::opaque(0xff, 0xf4, 0xce),
            success: Rgba::opaque(0x0f, 0x7b, 0x0f),
            success_background: Rgba::opaque(0xdf, 0xf6, 0xdd),
            attention: system_accent,
            attention_background: Rgba(0xf6, 0xf6, 0xf6, 0x80),
            scrollbar_thumb: Rgba::opaque(0xc2, 0xc2, 0xc2),
            scrollbar_thumb_hover: Rgba::opaque(0xa0, 0xa0, 0xa0),
        }
    }

    pub fn dark(system_accent: Rgba) -> Self {
        let accent = if system_accent == DEFAULT_ACCENT {
            Rgba::opaque(0x4c, 0xc2, 0xff)
        } else {
            system_accent.mix(WHITE, 0.55)
        };
        Self {
            dark: true,
            window: Rgba::opaque(0x20, 0x20, 0x20),
            layer: Rgba(0x3a, 0x3a, 0x3a, 0x4d),
            card: Rgba(0xff, 0xff, 0xff, 0x0d),
            card_stroke: Rgba(0x00, 0x00, 0x00, 0x19),
            control: Rgba(0xff, 0xff, 0xff, 0x0f),
            control_hover: Rgba(0xff, 0xff, 0xff, 0x15),
            control_pressed: Rgba(0xff, 0xff, 0xff, 0x08),
            control_stroke: Rgba(0xff, 0xff, 0xff, 0x12),
            control_strong_stroke: Rgba(0xff, 0xff, 0xff, 0x8b),
            subtle_hover: Rgba(0xff, 0xff, 0xff, 0x0f),
            subtle_pressed: Rgba(0xff, 0xff, 0xff, 0x0a),
            text_primary: WHITE,
            text_secondary: Rgba(0xff, 0xff, 0xff, 0xc5),
            text_tertiary: Rgba(0xff, 0xff, 0xff, 0x87),
            text_disabled: Rgba(0xff, 0xff, 0xff, 0x5d),
            text_on_accent: BLACK,
            accent,
            accent_hover: accent.with_alpha(0xe6),
            accent_pressed: accent.with_alpha(0xcc),
            accent_text: system_accent.mix(WHITE, 0.6),
            flyout: Rgba::opaque(0x2c, 0x2c, 0x2c),
            divider: Rgba(0xff, 0xff, 0xff, 0x15),
            shadow: Rgba(0x00, 0x00, 0x00, 0x40),
            critical: Rgba::opaque(0xff, 0x99, 0xa4),
            critical_background: Rgba::opaque(0x44, 0x27, 0x26),
            caution: Rgba::opaque(0xfc, 0xe1, 0x00),
            caution_background: Rgba::opaque(0x43, 0x35, 0x19),
            success: Rgba::opaque(0x6c, 0xcb, 0x5f),
            success_background: Rgba::opaque(0x39, 0x3d, 0x1b),
            attention: accent,
            attention_background: Rgba(0xff, 0xff, 0xff, 0x08),
            scrollbar_thumb: Rgba(0xff, 0xff, 0xff, 0x8b),
            scrollbar_thumb_hover: Rgba(0xff, 0xff, 0xff, 0xc5),
        }
    }
}

pub fn system_accent() -> Rgba {
    let theme = native_theme::Theme::from_system_or_default();
    let fill = theme.resolve_current().colors.accent.fill;
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgba::opaque(channel(fill.r), channel(fill.g), channel(fill.b))
}
