// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::select::{SearchableVec, Select, SelectEvent, SelectState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, IconName, IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    canvas, div, img, px, AppContext as _, Bounds, ClipboardItem, Context, Entity, ImageSource,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    Pixels, Point, Render, RenderImage, ScrollDelta, ScrollEvent, SharedString, StatefulInteractiveElement,
    Styled, Subscription, Window,
};
use tsm_core::{paths, AppConfig, Theme};
use tsm_ui::{
    hsla, palette, radius, render_image_from_rgba, spacing, CommandBar, InfoBar, Rgba, Severity, SettingsCard,
    SettingsSection, Text, Tone,
};

use crate::platform;
use crate::render::{self, RenderedTheme};

const LED_MARGIN: f32 = 12.0;
const SIDE_PANEL_WIDTH: f32 = 360.0;
const ZOOM_STEP: f32 = 0.25;
const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 4.0;
const LARGE_DISPLAY_EDGE: u32 = 1000;
const WATCH_INTERVAL: Duration = Duration::from_millis(400);
const DEFAULT_LED_COLOR: (u8, u8, u8) = (255, 255, 255);
const IDLE_HINT: &str = "Click the preview to read a point, drag to measure a zone";

type ThemeSelect = Entity<SelectState<SearchableVec<SharedString>>>;

#[derive(Clone, Copy, PartialEq)]
struct Zone {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

enum Readout {
    Idle,
    Point(u32, u32),
    Drawing(Zone),
    Zone(Zone),
}

impl Readout {
    fn title(&self) -> SharedString {
        match self {
            Readout::Idle => "No selection".into(),
            Readout::Point(x, y) => format!("X={x}, Y={y}").into(),
            Readout::Drawing(zone) => format!(
                "From [{}, {}] to [{}, {}]",
                zone.x,
                zone.y,
                zone.x + zone.width,
                zone.y + zone.height
            )
            .into(),
            Readout::Zone(zone) => {
                format!("X={}, Y={}, width={}, height={}", zone.x, zone.y, zone.width, zone.height).into()
            }
        }
    }

    fn clipboard_text(&self) -> Option<String> {
        match self {
            Readout::Idle => None,
            Readout::Point(x, y) => Some(format!("X: {x}\nY: {y}")),
            Readout::Drawing(zone) | Readout::Zone(zone) => Some(format!(
                "X: {}\nY: {}\nWIDTH: {}\nHEIGHT: {}",
                zone.x, zone.y, zone.width, zone.height
            )),
        }
    }

    fn zone(&self) -> Option<Zone> {
        match self {
            Readout::Drawing(zone) | Readout::Zone(zone) => Some(*zone),
            _ => None,
        }
    }
}

struct ThemeDetails {
    display_size: String,
    author: Option<String>,
}

pub struct ThemeEditor {
    config: Arc<AppConfig>,
    theme_name: String,
    theme_select: ThemeSelect,
    watched_file: PathBuf,
    last_modified: Option<SystemTime>,
    latest_render: Arc<AtomicU64>,
    preview: Option<Arc<RenderImage>>,
    preview_size: (u32, u32),
    details: Option<ThemeDetails>,
    led_color: (u8, u8, u8),
    zoom: f32,
    image_bounds: Rc<Cell<Bounds<Pixels>>>,
    drag_origin: Option<(u32, u32)>,
    readout: Readout,
    render_generation: u64,
    rendering: bool,
    status: (Severity, SharedString, Option<SharedString>),
    keep_on_top: bool,
    _subscriptions: Vec<Subscription>,
}

impl ThemeEditor {
    pub fn new(config: AppConfig, theme_name: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let theme_names: Vec<SharedString> =
            Theme::list(&paths::themes_dir()).into_iter().map(SharedString::from).collect();
        let selected = theme_names.iter().position(|name| name.as_ref() == theme_name).map(IndexPath::new);
        let theme_select =
            cx.new(|cx| SelectState::new(SearchableVec::new(theme_names), selected, window, cx).searchable(true));
        let subscriptions = vec![cx.subscribe_in(&theme_select, window, Self::on_theme_selected)];

        window.observe_window_appearance(|window, cx| tsm_ui::theme::follow_system_appearance(window, cx)).detach();

        let watched_file = render::theme_file(&theme_name);
        let mut editor = Self {
            config: Arc::new(config),
            last_modified: modified_time(&watched_file),
            watched_file,
            theme_name,
            theme_select,
            latest_render: Arc::new(AtomicU64::new(0)),
            preview: None,
            preview_size: (0, 0),
            details: None,
            led_color: DEFAULT_LED_COLOR,
            zoom: 1.0,
            image_bounds: Rc::new(Cell::new(Bounds::default())),
            drag_origin: None,
            readout: Readout::Idle,
            render_generation: 0,
            rendering: false,
            status: (Severity::Informational, "Rendering preview…".into(), None),
            keep_on_top: platform::supports_always_on_top(),
            _subscriptions: subscriptions,
        };
        editor.start_render(false, true, cx);
        editor.watch_theme_file(cx);
        if editor.keep_on_top {
            platform::set_always_on_top(window, true);
        }
        editor
    }

    pub fn open_theme_file(&self) {
        if let Err(error) = open::that_detached(&self.watched_file) {
            tracing::warn!("Cannot open {}: {error}", self.watched_file.display());
        }
    }

    fn watch_theme_file(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(WATCH_INTERVAL).await;
                if this.update(cx, |editor, cx| editor.check_theme_file(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn check_theme_file(&mut self, cx: &mut Context<Self>) {
        let modified = modified_time(&self.watched_file);
        if modified.is_none() || modified == self.last_modified {
            return;
        }
        tracing::debug!("The theme file has been updated, the preview will refresh");
        self.last_modified = modified;
        self.start_render(true, false, cx);
    }

    fn start_render(&mut self, save_preview: bool, fit_large_displays: bool, cx: &mut Context<Self>) {
        self.render_generation += 1;
        let generation = self.render_generation;
        self.rendering = true;
        let config = Arc::clone(&self.config);
        let theme_name = self.theme_name.clone();
        self.latest_render.store(generation, Ordering::SeqCst);
        let latest_render = Arc::clone(&self.latest_render);
        let scratch_file =
            std::env::temp_dir().join(format!("tsm-theme-editor-{}-{generation}.png", std::process::id()));
        let task = cx.background_executor().spawn(async move {
            let is_latest = || latest_render.load(Ordering::SeqCst) == generation;
            let result = render::render(&config, &theme_name, &scratch_file, save_preview, is_latest);
            let _ = std::fs::remove_file(&scratch_file);
            result
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |editor, cx| {
                if editor.render_generation == generation {
                    editor.apply_render(result, fit_large_displays);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn apply_render(&mut self, result: anyhow::Result<RenderedTheme>, fit_large_displays: bool) {
        self.rendering = false;
        match result {
            Ok(rendered) => {
                let (width, height) = rendered.image.dimensions();
                if fit_large_displays {
                    self.zoom = if width > LARGE_DISPLAY_EDGE || height > LARGE_DISPLAY_EDGE { 0.5 } else { 1.0 };
                }
                if (width, height) != self.preview_size {
                    self.readout = Readout::Idle;
                }
                self.preview_size = (width, height);
                self.preview = Some(render_image_from_rgba(&rendered.image));
                self.led_color = rendered.led_color;
                self.details = Some(ThemeDetails { display_size: rendered.display_size, author: rendered.author });
                self.status = (Severity::Informational, "The preview reloads every time theme.yaml is saved".into(), None);
            }
            Err(error) => {
                tracing::error!("Error in theme: {error:#}");
                if let Some(image) = render::error_image() {
                    self.preview_size = image.dimensions();
                    self.preview = Some(render_image_from_rgba(&image));
                }
                self.readout = Readout::Idle;
                self.details = None;
                self.status = (Severity::Error, "Error in theme".into(), Some(error.root_cause().to_string().into()));
            }
        }
    }

    fn on_theme_selected(
        &mut self,
        _: &ThemeSelect,
        event: &SelectEvent<SearchableVec<SharedString>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let SelectEvent::Confirm(Some(name)) = event else { return };
        if name.as_ref() == self.theme_name {
            return;
        }
        self.theme_name = name.to_string();
        self.watched_file = render::theme_file(&self.theme_name);
        self.last_modified = modified_time(&self.watched_file);
        self.readout = Readout::Idle;
        self.start_render(false, true, cx);
    }

    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom = ((zoom / ZOOM_STEP).round() * ZOOM_STEP).clamp(MIN_ZOOM, MAX_ZOOM);
        cx.notify();
    }

    fn theme_pixel(&self, position: Point<Pixels>) -> (u32, u32) {
        let bounds = self.image_bounds.get();
        let (width, height) = self.preview_size;
        let x = f32::from(position.x - bounds.origin.x) / self.zoom;
        let y = f32::from(position.y - bounds.origin.y) / self.zoom;
        let clamp = |value: f32, size: u32| value.floor().clamp(0.0, size.saturating_sub(1) as f32) as u32;
        (clamp(x, width), clamp(y, height))
    }

    fn zone_between(origin: (u32, u32), end: (u32, u32)) -> Zone {
        Zone {
            x: origin.0.min(end.0),
            y: origin.1.min(end.1),
            width: origin.0.abs_diff(end.0),
            height: origin.1.abs_diff(end.1),
        }
    }

    fn on_mouse_down(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let point = self.theme_pixel(event.position);
        self.drag_origin = Some(point);
        self.readout = Readout::Point(point.0, point.1);
        cx.notify();
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(origin) = self.drag_origin else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let zone = Self::zone_between(origin, self.theme_pixel(event.position));
        self.readout = Readout::Drawing(zone);
        cx.notify();
    }

    fn on_mouse_up(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(origin) = self.drag_origin.take() else { return };
        let end = self.theme_pixel(position);
        let zone = Self::zone_between(origin, end);
        self.readout = if zone.width > 0 && zone.height > 0 {
            Readout::Zone(zone)
        } else {
            Readout::Point(origin.0, origin.1)
        };
        cx.notify();
    }

    fn on_scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !event.modifiers.control {
            return;
        }
        let vertical = match event.delta {
            ScrollDelta::Pixels(delta) => f32::from(delta.y),
            ScrollDelta::Lines(delta) => delta.y,
        };
        if vertical > 0.0 {
            self.set_zoom(self.zoom + ZOOM_STEP, cx);
        } else if vertical < 0.0 {
            self.set_zoom(self.zoom - ZOOM_STEP, cx);
        }
        cx.stop_propagation();
    }

    fn render_canvas(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (r, g, b) = self.led_color;
        let led = Rgba::opaque(r, g, b);
        let zone_color = Rgba::opaque(255 - r, 255 - g, 255 - b);
        let width = self.preview_size.0 as f32 * self.zoom;
        let height = self.preview_size.1 as f32 * self.zoom;
        let bounds_cell = Rc::clone(&self.image_bounds);
        let zone = self.readout.zone().filter(|zone| zone.width > 0 && zone.height > 0);
        let zoom = self.zoom;

        let surface = div()
            .id("preview-surface")
            .relative()
            .w(px(width))
            .h(px(height))
            .cursor_crosshair()
            .when_some(self.preview.clone(), |surface, image| {
                surface.child(img(ImageSource::Render(image)).w(px(width)).h(px(height)))
            })
            .child(
                canvas(move |bounds, _, _| bounds_cell.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .when_some(zone, |surface, zone| {
                surface.child(
                    div()
                        .absolute()
                        .left(px(zone.x as f32 * zoom))
                        .top(px(zone.y as f32 * zoom))
                        .w(px(zone.width as f32 * zoom))
                        .h(px(zone.height as f32 * zoom))
                        .bg(hsla(zone_color.with_alpha(115)))
                        .border_1()
                        .border_color(hsla(zone_color)),
                )
            })
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, event: &MouseUpEvent, _, cx| {
                this.on_mouse_up(event.position, cx)
            }))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, event: &MouseUpEvent, _, cx| {
                this.on_mouse_up(event.position, cx)
            }));

        div()
            .id("preview-scroll")
            .flex_1()
            .h_full()
            .min_w_0()
            .overflow_scroll()
            .on_scroll(cx.listener(Self::on_scroll))
            .child(
                div().min_w_full().min_h_full().p(px(spacing::XXL)).flex().items_center().justify_center().child(
                    div()
                        .flex_none()
                        .p(px(LED_MARGIN))
                        .rounded(px(radius::OVERLAY))
                        .bg(hsla(led))
                        .shadow_md()
                        .child(surface),
                ),
            )
    }

    fn render_side_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette(cx);
        let details = match &self.details {
            Some(details) => {
                let (width, height) = self.preview_size;
                let mut line = format!("{} display · {width}×{height}", details.display_size);
                if let Some(author) = &details.author {
                    line.push_str(&format!(" · By {author}"));
                }
                line
            }
            None => "Theme could not be loaded".to_owned(),
        };
        let zoom_percent = format!("{:.0}%", self.zoom * 100.0);
        let clipboard_text = self.readout.clipboard_text();

        v_flex()
            .id("side-panel")
            .w(px(SIDE_PANEL_WIDTH))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .px(px(spacing::L))
            .pt(px(spacing::XL))
            .bg(hsla(p.layer.over(p.window)))
            .border_l_1()
            .border_color(hsla(p.card_stroke))
            .child(div().pb(px(spacing::XL)).child(Text::subtitle("Theme editor")))
            .child(
                SettingsSection::titled("Theme").child(
                    SettingsCard::new("theme", self.theme_name.clone())
                        .icon(IconName::Palette)
                        .description(details)
                        .footer(Select::new(&self.theme_select).w_full()),
                ),
            )
            .child(
                SettingsSection::titled("Measure").child(
                    SettingsCard::new("readout", self.readout.title())
                        .icon(IconName::Frame)
                        .description(IDLE_HINT)
                        .when_some(clipboard_text, |card, text| {
                            card.control(
                                Button::new("copy-readout")
                                    .icon(IconName::Copy)
                                    .ghost()
                                    .small()
                                    .tooltip("Copy as theme YAML")
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))
                                    }),
                            )
                        }),
                ),
            )
            .child(
                SettingsSection::titled("View")
                    .child(
                        SettingsCard::new("zoom", "Zoom")
                            .icon(IconName::Search)
                            .description("Ctrl + mouse wheel also zooms")
                            .control(
                                h_flex()
                                    .gap(px(spacing::XS))
                                    .child(
                                        Button::new("zoom-out")
                                            .icon(IconName::Minus)
                                            .ghost()
                                            .small()
                                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(this.zoom - ZOOM_STEP, cx))),
                                    )
                                    .child(div().w(px(44.)).flex().justify_center().child(Text::body(zoom_percent)))
                                    .child(
                                        Button::new("zoom-in")
                                            .icon(IconName::Plus)
                                            .ghost()
                                            .small()
                                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(this.zoom + ZOOM_STEP, cx))),
                                    ),
                            ),
                    )
                    .when(platform::supports_always_on_top(), |section| {
                        section.child(
                            SettingsCard::new("on-top", "Keep on top")
                                .icon(IconName::Inbox)
                                .description("Stay visible while you edit theme.yaml")
                                .control(
                                    Switch::new("on-top-switch").checked(self.keep_on_top).on_click(cx.listener(
                                        |this, checked: &bool, window, cx| {
                                            this.keep_on_top = *checked;
                                            platform::set_always_on_top(window, *checked);
                                            cx.notify();
                                        },
                                    )),
                                ),
                        )
                    }),
            )
            .when(self.rendering, |panel| panel.child(Text::caption("Rendering…").tone(Tone::Tertiary)))
    }
}

impl Render for ThemeEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette(cx);
        let (severity, title, message) = self.status.clone();
        v_flex()
            .size_full()
            .bg(hsla(p.window))
            .text_color(hsla(p.text_primary))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .child(self.render_canvas(cx))
                    .child(self.render_side_panel(cx)),
            )
            .child(
                CommandBar::new()
                    .leading(InfoBar::new(severity, title).when_some(message, |bar, message| bar.message(message)))
                    .trailing(
                        Button::new("open-folder").label("Open theme folder").on_click(cx.listener(|this, _, _, _| {
                            let folder = paths::themes_dir().join(&this.theme_name);
                            if let Err(error) = open::that_detached(&folder) {
                                tracing::warn!("Cannot open {}: {error}", folder.display());
                            }
                        })),
                    )
                    .trailing(
                        Button::new("edit-theme")
                            .primary()
                            .label("Edit theme.yaml")
                            .on_click(cx.listener(|this, _, _, _| this.open_theme_file())),
                    ),
            )
    }
}

fn modified_time(path: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|metadata| metadata.modified()).ok()
}
