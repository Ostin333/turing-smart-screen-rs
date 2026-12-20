// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Arc;

use gpui_kit::component::{h_flex, v_flex, Icon, IconName, Sizable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    div, img, px, AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, ImageSource,
    InteractiveElement, IntoElement, ObjectFit, ParentElement, RenderImage, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, StyledImage, Window,
};

use crate::theme::palette;
use crate::tokens::{radius, spacing, typography, Rgba, TypeStyle};

pub fn hsla(color: Rgba) -> Hsla {
    gpui_kit::Rgba {
        r: color.0 as f32 / 255.0,
        g: color.1 as f32 / 255.0,
        b: color.2 as f32 / 255.0,
        a: color.3 as f32 / 255.0,
    }
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Disabled,
    Accent,
    Critical,
}

impl Tone {
    fn color(self, cx: &App) -> Hsla {
        let p = palette(cx);
        hsla(match self {
            Tone::Primary => p.text_primary,
            Tone::Secondary => p.text_secondary,
            Tone::Tertiary => p.text_tertiary,
            Tone::Disabled => p.text_disabled,
            Tone::Accent => p.accent_text,
            Tone::Critical => p.critical,
        })
    }
}

#[derive(IntoElement)]
pub struct Text {
    content: SharedString,
    style: TypeStyle,
    tone: Tone,
}

impl Text {
    pub fn new(style: TypeStyle, content: impl Into<SharedString>) -> Self {
        Self { content: content.into(), style, tone: Tone::Primary }
    }

    pub fn caption(content: impl Into<SharedString>) -> Self {
        Self::new(typography::CAPTION, content).tone(Tone::Secondary)
    }

    pub fn body(content: impl Into<SharedString>) -> Self {
        Self::new(typography::BODY, content)
    }

    pub fn body_strong(content: impl Into<SharedString>) -> Self {
        Self::new(typography::BODY_STRONG, content)
    }

    pub fn subtitle(content: impl Into<SharedString>) -> Self {
        Self::new(typography::SUBTITLE, content)
    }

    pub fn title(content: impl Into<SharedString>) -> Self {
        Self::new(typography::TITLE, content)
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for Text {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        type_style(div(), self.style).text_color(self.tone.color(cx)).child(self.content)
    }
}

pub fn type_style(element: Div, style: TypeStyle) -> Div {
    element
        .text_size(px(style.size))
        .line_height(px(style.line_height))
        .when(style.semibold, |element| element.font_weight(FontWeight::SEMIBOLD))
}

#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    description: Option<SharedString>,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), description: None }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .gap(px(spacing::XS))
            .pb(px(spacing::XL))
            .child(Text::title(self.title))
            .when_some(self.description, |header, description| {
                header.child(Text::body(description).tone(Tone::Secondary))
            })
    }
}

#[derive(IntoElement)]
pub struct SettingsSection {
    title: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl SettingsSection {
    pub fn new() -> Self {
        Self { title: None, children: Vec::new() }
    }

    pub fn titled(title: impl Into<SharedString>) -> Self {
        Self { title: Some(title.into()), children: Vec::new() }
    }
}

impl Default for SettingsSection {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .gap(px(spacing::SETTINGS_CARD_GAP))
            .pb(px(spacing::XL))
            .when_some(self.title, |section, title| {
                section.child(div().pb(px(spacing::XS)).child(Text::body_strong(title)))
            })
            .children(self.children)
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct SettingsCard {
    id: ElementId,
    icon: Option<IconName>,
    title: SharedString,
    description: Option<SharedString>,
    control: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_click: Option<ClickHandler>,
    disabled: bool,
}

impl SettingsCard {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            title: title.into(),
            description: None,
            control: None,
            footer: None,
            on_click: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for SettingsCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let clickable = self.on_click.is_some() && !self.disabled;
        let title_tone = if self.disabled { Tone::Disabled } else { Tone::Primary };
        let description_tone = if self.disabled { Tone::Disabled } else { Tone::Secondary };

        let header = h_flex()
            .w_full()
            .min_h(px(spacing::SETTINGS_CARD_MIN_HEIGHT))
            .px(px(spacing::L))
            .py(px(spacing::M))
            .gap(px(spacing::L))
            .when_some(self.icon, |row, icon| {
                row.child(Icon::new(icon).with_size(px(20.)).text_color(title_tone.color(cx)))
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(Text::body(self.title).tone(title_tone))
                    .when_some(self.description, |column, description| {
                        column.child(Text::caption(description).tone(description_tone))
                    }),
            )
            .when_some(self.control, |row, control| row.child(div().flex_none().child(control)))
            .when(clickable, |row| {
                row.child(Icon::new(IconName::ChevronRight).small().text_color(Tone::Secondary.color(cx)))
            });

        v_flex()
            .id(self.id)
            .w_full()
            .rounded(px(radius::CONTROL))
            .bg(hsla(p.card.over(p.window)))
            .border_1()
            .border_color(hsla(p.card_stroke))
            .child(header)
            .when_some(self.footer, |card, footer| {
                card.child(
                    div()
                        .border_t_1()
                        .border_color(hsla(p.divider))
                        .px(px(spacing::L))
                        .py(px(spacing::M))
                        .child(footer),
                )
            })
            .when_some(self.on_click.filter(|_| clickable), |card, handler| {
                card.cursor_pointer()
                    .hover(|style| style.bg(hsla(p.control_hover.over(p.window))))
                    .active(|style| style.bg(hsla(p.control_pressed.over(p.window))))
                    .on_click(handler)
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Informational,
    Success,
    Warning,
    Error,
}

#[derive(IntoElement)]
pub struct InfoBar {
    severity: Severity,
    title: SharedString,
    message: Option<SharedString>,
}

impl InfoBar {
    pub fn new(severity: Severity, title: impl Into<SharedString>) -> Self {
        Self { severity, title: title.into(), message: None }
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl RenderOnce for InfoBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let (icon, icon_color, background) = match self.severity {
            Severity::Informational => (IconName::Info, p.attention, p.attention_background.over(p.window)),
            Severity::Success => (IconName::CircleCheck, p.success, p.success_background),
            Severity::Warning => (IconName::TriangleAlert, p.caution, p.caution_background),
            Severity::Error => (IconName::CircleX, p.critical, p.critical_background),
        };
        h_flex()
            .w_full()
            .min_w_0()
            .items_start()
            .gap(px(spacing::M))
            .px(px(spacing::L))
            .py(px(spacing::M))
            .rounded(px(radius::CONTROL))
            .bg(hsla(background))
            .border_1()
            .border_color(hsla(p.card_stroke))
            .child(div().pt(px(2.)).child(Icon::new(icon).with_size(px(16.)).text_color(hsla(icon_color))))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .flex_wrap()
                    .gap_x(px(spacing::M))
                    .child(Text::body_strong(self.title))
                    .when_some(self.message, |row, message| row.child(Text::body(message))),
            )
    }
}

#[derive(Clone)]
pub struct NavItem {
    pub icon: IconName,
    pub label: SharedString,
}

impl NavItem {
    pub fn new(icon: IconName, label: impl Into<SharedString>) -> Self {
        Self { icon, label: label.into() }
    }
}

type SelectHandler = Arc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct NavigationPane {
    header: Option<AnyElement>,
    items: Vec<NavItem>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

impl NavigationPane {
    pub fn new(items: Vec<NavItem>, selected: usize) -> Self {
        Self { header: None, items, selected, on_select: None }
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Arc::new(handler));
        self
    }
}

impl RenderOnce for NavigationPane {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let items = self.items.into_iter().enumerate().map(|(index, item)| {
            let selected = index == self.selected;
            let handler = self.on_select.clone();
            h_flex()
                .id(("nav-item", index))
                .relative()
                .h(px(spacing::NAV_ITEM_HEIGHT))
                .px(px(spacing::M))
                .gap(px(spacing::L))
                .rounded(px(radius::CONTROL))
                .cursor_pointer()
                .when(selected, |row| row.bg(hsla(p.subtle_hover)))
                .hover(|style| style.bg(hsla(p.subtle_hover)))
                .active(|style| style.bg(hsla(p.subtle_pressed)))
                .when(selected, |row| {
                    row.child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px((spacing::NAV_ITEM_HEIGHT - 16.0) / 2.0))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded(px(1.5))
                            .bg(hsla(p.accent)),
                    )
                })
                .child(Icon::new(item.icon).with_size(px(16.)).text_color(hsla(p.text_primary)))
                .child(Text::body(item.label))
                .when_some(handler, |row, handler| {
                    row.on_click(move |_, window, cx| handler(&index, window, cx))
                })
        });

        v_flex()
            .w(px(spacing::NAV_PANE_WIDTH))
            .h_full()
            .flex_none()
            .px(px(spacing::XS))
            .gap(px(spacing::XXS))
            .when_some(self.header, |pane, header| pane.child(div().px(px(spacing::M)).pb(px(spacing::L)).child(header)))
            .children(items)
    }
}

#[derive(IntoElement)]
pub struct CommandBar {
    leading: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
}

impl CommandBar {
    pub fn new() -> Self {
        Self { leading: Vec::new(), trailing: Vec::new() }
    }

    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading.push(element.into_any_element());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }
}

impl Default for CommandBar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CommandBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        h_flex()
            .w_full()
            .flex_none()
            .px(px(spacing::XL))
            .py(px(spacing::L))
            .gap(px(spacing::S))
            .bg(hsla(p.layer.over(p.window)))
            .border_t_1()
            .border_color(hsla(p.card_stroke))
            .child(h_flex().flex_1().min_w_0().gap(px(spacing::M)).children(self.leading))
            .children(self.trailing)
    }
}

#[derive(IntoElement)]
pub struct ImagePreview {
    image: Option<Arc<RenderImage>>,
    width: f32,
    height: f32,
    placeholder: SharedString,
}

impl ImagePreview {
    pub fn new(image: Option<Arc<RenderImage>>, width: f32, height: f32) -> Self {
        Self { image, width, height, placeholder: "No preview".into() }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl RenderOnce for ImagePreview {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let frame = div()
            .w(px(self.width))
            .h(px(self.height))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::CARD))
            .overflow_hidden()
            .bg(hsla(p.subtle_hover))
            .border_1()
            .border_color(hsla(p.card_stroke));
        match self.image {
            Some(image) => frame.child(
                img(ImageSource::Render(image))
                    .w(px(self.width))
                    .h(px(self.height))
                    .object_fit(ObjectFit::Contain),
            ),
            None => frame.child(Text::caption(self.placeholder)),
        }
    }
}

pub fn render_image_from_rgba(image: &image::RgbaImage) -> Arc<RenderImage> {
    let mut bgra = image.clone();
    for pixel in bgra.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(bgra)]))
}

pub const THEME_CARD_WIDTH: f32 = 176.0;
pub const THEME_THUMBNAIL_WIDTH: f32 = 160.0;
pub const THEME_THUMBNAIL_HEIGHT: f32 = 108.0;

#[derive(IntoElement)]
pub struct ThemeCard {
    id: ElementId,
    image: Option<Arc<RenderImage>>,
    image_size: (f32, f32),
    title: SharedString,
    caption: Option<SharedString>,
    placeholder: SharedString,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl ThemeCard {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            image: None,
            image_size: (THEME_THUMBNAIL_WIDTH, THEME_THUMBNAIL_HEIGHT),
            title: title.into(),
            caption: None,
            placeholder: "No preview".into(),
            selected: false,
            on_click: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn image(mut self, image: Option<Arc<RenderImage>>) -> Self {
        if let Some(image) = &image {
            let size = image.size(0);
            let (width, height) = (size.width.0 as f32, size.height.0 as f32);
            if width > 0.0 && height > 0.0 {
                let scale = (THEME_THUMBNAIL_WIDTH / width).min(THEME_THUMBNAIL_HEIGHT / height);
                self.image_size = (width * scale, height * scale);
            }
        }
        self.image = image;
        self
    }

    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ThemeCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let (image_width, image_height) = self.image_size;
        let thumbnail = div()
            .w(px(THEME_THUMBNAIL_WIDTH))
            .h(px(THEME_THUMBNAIL_HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::CONTROL))
            .overflow_hidden()
            .bg(hsla(p.subtle_hover))
            .child(match self.image {
                Some(image) => img(ImageSource::Render(image))
                    .w(px(image_width))
                    .h(px(image_height))
                    .rounded(px(radius::CONTROL))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element(),
                None => Text::caption(self.placeholder).tone(Tone::Tertiary).into_any_element(),
            });
        let stroke = if self.selected { p.accent } else { p.card_stroke };
        let background = if self.selected { p.subtle_hover.over(p.card.over(p.window)) } else { p.card.over(p.window) };

        v_flex()
            .id(self.id)
            .w(px(THEME_CARD_WIDTH))
            .flex_none()
            .p(px(spacing::S - 1.0))
            .gap(px(spacing::S))
            .rounded(px(radius::CARD))
            .bg(hsla(background))
            .border_2()
            .border_color(hsla(stroke))
            .cursor_pointer()
            .hover(|style| style.bg(hsla(p.control_hover.over(p.window))))
            .active(|style| style.bg(hsla(p.control_pressed.over(p.window))))
            .child(thumbnail)
            .child(
                v_flex()
                    .px(px(spacing::XXS))
                    .min_w_0()
                    .child(div().overflow_hidden().whitespace_nowrap().text_ellipsis().child(
                        Text::new(if self.selected { typography::BODY_STRONG } else { typography::BODY }, self.title),
                    ))
                    .when_some(self.caption, |column, caption| column.child(Text::caption(caption))),
            )
            .when_some(self.on_click, |card, handler| card.on_click(handler))
    }
}

#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    items: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

impl SegmentedControl {
    pub fn new(id: impl Into<ElementId>, items: impl IntoIterator<Item = impl Into<SharedString>>, selected: usize) -> Self {
        Self { id: id.into(), items: items.into_iter().map(Into::into).collect(), selected, on_select: None }
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Arc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette(cx);
        let segments = self.items.into_iter().enumerate().map(|(index, label)| {
            let selected = index == self.selected;
            let handler = self.on_select.clone();
            div()
                .id(index)
                .relative()
                .h(px(spacing::CONTROL_HEIGHT - 6.0))
                .px(px(spacing::M))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::CONTROL))
                .border_1()
                .cursor_pointer()
                .when(selected, |segment| {
                    segment
                        .bg(hsla(p.control.over(p.window)))
                        .border_color(hsla(p.control_stroke))
                        .child(
                            div()
                                .absolute()
                                .bottom(px(1.))
                                .left_0()
                                .right_0()
                                .flex()
                                .justify_center()
                                .child(div().w(px(16.)).h(px(3.)).rounded(px(1.5)).bg(hsla(p.accent))),
                        )
                })
                .when(!selected, |segment| {
                    segment
                        .border_color(gpui_kit::transparent_black())
                        .hover(|style| style.bg(hsla(p.subtle_hover)))
                        .active(|style| style.bg(hsla(p.subtle_pressed)))
                })
                .child(Text::body(label).tone(if selected { Tone::Primary } else { Tone::Secondary }))
                .when_some(handler, |segment, handler| {
                    segment.on_click(move |_, window, cx| handler(&index, window, cx))
                })
        });
        h_flex()
            .id(self.id)
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(radius::CONTROL + 2.0))
            .bg(hsla(p.subtle_hover))
            .border_1()
            .border_color(hsla(p.control_stroke))
            .children(segments)
    }
}
