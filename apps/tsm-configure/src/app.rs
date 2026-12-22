// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, Disableable as _, IconName, IndexPath};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    canvas, div, point, px, AppContext as _, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, PathPromptOptions, Pixels, Render, RenderImage, ScrollHandle, SharedString, StatefulInteractiveElement,
    Styled, Subscription, Window,
};
use tsm_core::config_file::ConfigFile;
use tsm_core::{paths, AppConfig, HwSensors};
use tsm_monitor::theme_package::{self, ImportedTheme};
use tsm_ui::{
    hsla, palette, render_image_from_rgba, spacing, CommandBar, ImagePreview, InfoBar, NavItem, NavigationPane,
    PageHeader, SegmentedControl, Severity, SettingsCard, SettingsSection, Text, ThemeCard, Tone, THEME_CARD_WIDTH,
    THEME_THUMBNAIL_HEIGHT, THEME_THUMBNAIL_WIDTH,
};

use crate::model::{self, Appearance, GridMove, Orientation, Settings, ThemeInfo};
use crate::platform;

const AUTOMATIC_DETECTION: &str = "Automatic detection";
const NONE: &str = "None";
const CONTROL_WIDTH: f32 = 260.0;
const SIDE_PREVIEW_MAX: f32 = 320.0;
const CITY_SEARCH_DELAY: std::time::Duration = std::time::Duration::from_millis(300);
const CITY_SEARCH_MIN_CHARS: usize = 2;
const THEME_GRID_GAP: f32 = spacing::S;
const THUMBNAIL_PIXEL_SCALE: f32 = 1.5;
const THUMBNAIL_BATCH: usize = 8;
const APPEARANCES: [Appearance; 2] = [Appearance::Dark, Appearance::Light];
const ORIENTATIONS: [Orientation; 2] = [Orientation::Landscape, Orientation::Portrait];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Display,
    Theme,
    Sensors,
    WeatherAndPing,
    Startup,
}

const PAGES: [Page; 5] = [Page::Display, Page::Theme, Page::Sensors, Page::WeatherAndPing, Page::Startup];

impl Page {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "display" => Page::Display,
            "theme" => Page::Theme,
            "sensors" => Page::Sensors,
            "weather" => Page::WeatherAndPing,
            "startup" => Page::Startup,
            _ => return None,
        })
    }

    fn nav_item(self) -> NavItem {
        match self {
            Page::Display => NavItem::new(IconName::LayoutDashboard, "Display"),
            Page::Theme => NavItem::new(IconName::Palette, "Theme"),
            Page::Sensors => NavItem::new(IconName::Cpu, "Hardware sensors"),
            Page::WeatherAndPing => NavItem::new(IconName::Globe, "Weather & ping"),
            Page::Startup => NavItem::new(IconName::Play, "Startup"),
        }
    }
}

type StringSelect = Entity<SelectState<Vec<SharedString>>>;

pub struct ConfigureWindow {
    page: Page,
    settings: Settings,
    themes: Vec<ThemeInfo>,
    autostart: bool,
    is_admin: bool,
    preview: Option<Arc<RenderImage>>,
    thumbnails: HashMap<String, Option<Arc<RenderImage>>>,
    appearance: Appearance,
    orientation: Orientation,
    theme_grid_focus: FocusHandle,
    page_scroll: ScrollHandle,
    grid_columns: Rc<Cell<usize>>,
    card_extents: Rc<RefCell<HashMap<String, CardExtent>>>,
    status: Option<(Severity, SharedString)>,
    model_select: StringSelect,
    size_select: StringSelect,
    com_select: StringSelect,
    orientation_select: StringSelect,
    sensors_select: StringSelect,
    ethernet_select: StringSelect,
    wifi_select: StringSelect,
    fan_select: StringSelect,
    units_select: StringSelect,
    language_select: StringSelect,
    brightness: Entity<SliderState>,
    ping_input: Entity<InputState>,
    api_key_input: Entity<InputState>,
    latitude_input: Entity<InputState>,
    longitude_input: Entity<InputState>,
    city_input: Entity<InputState>,
    city_results: Vec<CityResult>,
    city_search_generation: u64,
    picked_city: Option<String>,
    _subscriptions: Vec<Subscription>,
}

#[derive(Clone, Copy)]
struct CardExtent {
    top: Pixels,
    bottom: Pixels,
}

struct ThemeGridCard {
    theme: String,
    title: String,
    caption: Option<String>,
}

#[derive(Clone)]
struct CityResult {
    label: SharedString,
    latitude: f64,
    longitude: f64,
}

fn shared(items: impl IntoIterator<Item = impl Into<SharedString>>) -> Vec<SharedString> {
    items.into_iter().map(Into::into).collect()
}

fn load_config_file(path: &std::path::Path) -> anyhow::Result<ConfigFile> {
    match ConfigFile::load(path) {
        Err(error)
            if error
                .root_cause()
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(ConfigFile::from_text(DEFAULT_CONFIG))
        }
        other => other,
    }
}

fn with_saved_choice(items: impl Iterator<Item = String>, saved: Option<&str>) -> Vec<String> {
    let mut items: Vec<String> = items.collect();
    if let Some(saved) = saved.filter(|saved| !saved.is_empty())
        && !items.iter().any(|item| item == saved)
    {
        items.push(saved.to_owned());
    }
    items
}

fn select(
    items: Vec<SharedString>,
    selected: &str,
    window: &mut Window,
    cx: &mut Context<ConfigureWindow>,
) -> StringSelect {
    let index = items.iter().position(|item| item.as_ref() == selected).unwrap_or(0);
    cx.new(|cx| SelectState::new(items, Some(IndexPath::new(index)), window, cx))
}

fn input(value: &str, window: &mut Window, cx: &mut Context<ConfigureWindow>) -> Entity<InputState> {
    let value = SharedString::from(value.to_owned());
    cx.new(|cx| InputState::new(window, cx).default_value(value))
}

impl ConfigureWindow {
    pub fn new(page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let themes = model::scan_all_themes();
        let config = AppConfig::load_default();
        let (settings, status) = match &config {
            Ok(config) => (Settings::from_config(config, &themes), None),
            Err(error) => {
                let fallback = AppConfig::parse(DEFAULT_CONFIG).expect("built-in configuration is valid");
                (
                    Settings::from_config(&fallback, &themes),
                    Some((Severity::Error, SharedString::from(format!("{error:#}")))),
                )
            }
        };

        let com_ports = std::iter::once(AUTOMATIC_DETECTION.to_owned())
            .chain(serialport::available_ports().unwrap_or_default().into_iter().map(|port| port.port_name));
        let interfaces = std::iter::once(NONE.to_owned()).chain(tsm_sensors::network_interfaces());

        let model_select = select(shared(model::MODELS), &settings.model, window, cx);
        let size_select = select(shared(model::sizes_for_model(&settings.model)), &settings.size, window, cx);
        let com_select = select(
            shared(with_saved_choice(com_ports, settings.com_port.as_deref())),
            settings.com_port.as_deref().unwrap_or(AUTOMATIC_DETECTION),
            window,
            cx,
        );
        let orientation_select = select(
            shared(["Classic", "Reverse"]),
            if settings.reverse { "Reverse" } else { "Classic" },
            window,
            cx,
        );
        let sensors_select = select(
            shared(model::HW_SENSORS.iter().map(|(_, label)| *label)),
            sensors_label(settings.hw_sensors),
            window,
            cx,
        );
        let interfaces: Vec<String> = interfaces.collect();
        let ethernet_select = select(
            shared(with_saved_choice(interfaces.iter().cloned(), settings.ethernet.as_deref())),
            settings.ethernet.as_deref().unwrap_or(NONE),
            window,
            cx,
        );
        let wifi_select = select(
            shared(with_saved_choice(interfaces.into_iter(), settings.wifi.as_deref())),
            settings.wifi.as_deref().unwrap_or(NONE),
            window,
            cx,
        );
        let fan_select = select(shared(fan_choices()), settings.cpu_fan.as_deref().unwrap_or(AUTOMATIC_DETECTION), window, cx);
        let units_select = select(
            shared(model::WEATHER_UNITS.iter().map(|(_, label)| *label)),
            label_for(&model::WEATHER_UNITS, &settings.weather_units),
            window,
            cx,
        );
        let language_select = select(
            shared(model::WEATHER_LANGUAGES.iter().map(|(_, label)| *label)),
            label_for(model::WEATHER_LANGUAGES, &settings.weather_language),
            window,
            cx,
        );
        let brightness_value = settings.brightness as f32;
        let brightness =
            cx.new(|_| SliderState::new().min(0.).max(100.).step(1.).default_value(brightness_value));
        let ping_input = input(&settings.ping, window, cx);
        let api_key_input = cx.new(|cx| {
            InputState::new(window, cx).masked(true).default_value(SharedString::from(settings.weather_api_key.clone()))
        });
        let latitude_input = input(&settings.weather_latitude, window, cx);
        let longitude_input = input(&settings.weather_longitude, window, cx);
        let city_input = cx.new(|cx| InputState::new(window, cx).placeholder("City name"));

        let mut subscriptions = vec![
            cx.subscribe_in(&model_select, window, Self::on_model_selected),
            cx.subscribe_in(&size_select, window, Self::on_size_selected),
            cx.subscribe(&brightness, |this, _, event: &SliderEvent, cx| {
                let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
                this.settings.brightness = value.end().round() as u8;
                cx.notify();
            }),
            cx.subscribe_in(&city_input, window, |this, _, event: &InputEvent, _, cx| match event {
                InputEvent::PressEnter { .. } => this.search_city(std::time::Duration::ZERO, cx),
                InputEvent::Change => this.search_city(CITY_SEARCH_DELAY, cx),
                _ => {}
            }),
        ];
        for simple in [&com_select, &orientation_select, &sensors_select, &ethernet_select, &wifi_select, &fan_select, &units_select, &language_select] {
            subscriptions.push(cx.subscribe_in(simple, window, |this, _, _: &SelectEvent<Vec<SharedString>>, _, cx| {
                this.collect_selects(cx);
                cx.notify();
            }));
        }

        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.refresh_own_themes(cx);
            }
        }));
        window.observe_window_appearance(tsm_ui::theme::follow_system_appearance).detach();

        let saved_modern = themes.iter().find(|theme| theme.name == settings.theme && theme.is_modern());
        let appearance = saved_modern.map_or(Appearance::Dark, ThemeInfo::appearance_or_dark);
        let orientation = saved_modern.map_or(Orientation::Landscape, |theme| theme.orientation);
        let theme_grid_focus = cx.focus_handle().tab_stop(true);
        if page == Page::Theme {
            theme_grid_focus.focus(window, cx);
        }

        let mut this = Self {
            page,
            settings,
            themes,
            autostart: platform::is_autostart_enabled(),
            is_admin: platform::is_admin(),
            preview: None,
            thumbnails: HashMap::new(),
            appearance,
            orientation,
            theme_grid_focus,
            page_scroll: ScrollHandle::new(),
            grid_columns: Rc::new(Cell::new(1)),
            card_extents: Rc::default(),
            status,
            model_select,
            size_select,
            com_select,
            orientation_select,
            sensors_select,
            ethernet_select,
            wifi_select,
            fan_select,
            units_select,
            language_select,
            brightness,
            ping_input,
            api_key_input,
            latitude_input,
            longitude_input,
            city_input,
            city_results: Vec::new(),
            city_search_generation: 0,
            picked_city: None,
            _subscriptions: subscriptions,
        };
        this.load_preview();
        this.load_thumbnails(cx);
        this
    }

    fn selected(select: &StringSelect, cx: &Context<Self>) -> Option<String> {
        select.read(cx).selected_value().map(|value| value.to_string())
    }

    fn collect_selects(&mut self, cx: &mut Context<Self>) {
        let pick = |select: &StringSelect, cx: &Context<Self>| Self::selected(select, cx);
        self.settings.com_port = pick(&self.com_select, cx).filter(|port| port != AUTOMATIC_DETECTION);
        self.settings.reverse = pick(&self.orientation_select, cx).as_deref() == Some("Reverse");
        if let Some(label) = pick(&self.sensors_select, cx)
            && let Some((kind, _)) = model::HW_SENSORS.iter().find(|(_, l)| *l == label) {
                self.settings.hw_sensors = *kind;
            }
        self.settings.ethernet = pick(&self.ethernet_select, cx).filter(|name| name != NONE);
        self.settings.wifi = pick(&self.wifi_select, cx).filter(|name| name != NONE);
        self.settings.cpu_fan = pick(&self.fan_select, cx)
            .filter(|fan| fan != AUTOMATIC_DETECTION)
            .map(|fan| fan.split(' ').next().unwrap_or_default().to_owned());
        if let Some(label) = pick(&self.units_select, cx)
            && let Some((key, _)) = model::WEATHER_UNITS.iter().find(|(_, l)| *l == label) {
                self.settings.weather_units = (*key).to_owned();
            }
        if let Some(label) = pick(&self.language_select, cx)
            && let Some((key, _)) = model::WEATHER_LANGUAGES.iter().find(|(_, l)| *l == label) {
                self.settings.weather_language = (*key).to_owned();
            }
    }

    fn collect_inputs(&mut self, cx: &mut Context<Self>) {
        self.settings.ping = self.ping_input.read(cx).value().to_string();
        self.settings.weather_api_key = self.api_key_input.read(cx).value().to_string();
        self.settings.weather_latitude = self.latitude_input.read(cx).value().to_string();
        self.settings.weather_longitude = self.longitude_input.read(cx).value().to_string();
    }

    fn on_model_selected(
        &mut self,
        _: &StringSelect,
        event: &SelectEvent<Vec<SharedString>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let SelectEvent::Confirm(Some(model)) = event else { return };
        self.settings.model = model.to_string();
        let sizes = shared(model::sizes_for_model(model));
        if !sizes.iter().any(|size| size.as_ref() == self.settings.size) {
            self.settings.size = sizes.first().map(|size| size.to_string()).unwrap_or_default();
        }
        let size = self.settings.size.clone();
        self.size_select.update(cx, |state, cx| {
            state.set_items(sizes.clone(), window, cx);
            state.set_selected_value(&SharedString::from(size), window, cx);
        });
        self.refresh_themes(window, cx);
    }

    fn on_size_selected(
        &mut self,
        _: &StringSelect,
        event: &SelectEvent<Vec<SharedString>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let SelectEvent::Confirm(Some(size)) = event else { return };
        self.settings.size = size.to_string();
        self.refresh_themes(window, cx);
    }

    fn refresh_themes(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let names = theme_names(&self.themes, &self.settings.size);
        if !names.contains(&self.settings.theme) {
            self.settings.theme = names.first().cloned().unwrap_or_default();
        }
        self.load_preview();
        cx.notify();
    }

    fn select_theme(&mut self, theme: String, cx: &mut Context<Self>) {
        if theme != self.settings.theme {
            self.settings.theme = theme;
            self.load_preview();
        }
        cx.notify();
    }

    fn theme_grid(&self) -> [Vec<ThemeGridCard>; 3] {
        let themes = model::themes_for_size(&self.themes, &self.settings.size);
        let own = model::own_themes(&themes)
            .into_iter()
            .map(|theme| ThemeGridCard {
                theme: theme.name.clone(),
                title: theme.name.clone(),
                caption: Some(theme.orientation.label().to_owned()),
            })
            .collect();
        let modern = model::group_families(&themes)
            .iter()
            .filter_map(|family| {
                let theme = model::pick_variant(family, self.appearance, self.orientation, &self.settings.theme)?;
                Some(ThemeGridCard {
                    theme: theme.name.clone(),
                    title: family.name.clone(),
                    caption: Some(format!("{} · {}", theme.appearance_or_dark().label(), theme.orientation.label())),
                })
            })
            .collect();
        let legacy = model::legacy_themes(&themes)
            .into_iter()
            .map(|theme| ThemeGridCard { theme: theme.name.clone(), title: theme.name.clone(), caption: None })
            .collect();
        [own, modern, legacy]
    }

    fn set_variant(&mut self, appearance: Appearance, orientation: Orientation, cx: &mut Context<Self>) {
        self.appearance = appearance;
        self.orientation = orientation;
        let themes = model::themes_for_size(&self.themes, &self.settings.size);
        let current = themes.iter().copied().find(|theme| theme.name == self.settings.theme && theme.is_modern());
        let replacement = current.and_then(|current| {
            let families = model::group_families(&themes);
            let family = families.iter().find(|family| family.name.eq_ignore_ascii_case(current.family_name()))?;
            model::pick_variant(family, appearance, orientation, &self.settings.theme).map(|theme| theme.name.clone())
        });
        match replacement {
            Some(theme) => self.select_theme(theme, cx),
            None => cx.notify(),
        }
    }

    fn on_theme_grid_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let modifiers = &event.keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.shift || modifiers.platform {
            return;
        }
        let direction = match event.keystroke.key.as_str() {
            "left" => GridMove::Left,
            "right" => GridMove::Right,
            "up" => GridMove::Up,
            "down" => GridMove::Down,
            _ => return,
        };
        cx.stop_propagation();
        let grid = self.theme_grid();
        let sections = grid.each_ref().map(Vec::len);
        let cards: Vec<ThemeGridCard> = grid.into_iter().flatten().collect();
        if cards.is_empty() {
            return;
        }
        let next = match cards.iter().position(|card| card.theme == self.settings.theme) {
            Some(current) => model::grid_move(&sections, self.grid_columns.get(), current, direction),
            None => 0,
        };
        let theme = cards[next].theme.clone();
        if let Some(extent) = self.card_extents.borrow().get(&theme) {
            scroll_into_view(&self.page_scroll, *extent);
        }
        self.select_theme(theme, cx);
    }

    fn load_thumbnails(&self, cx: &mut Context<Self>) {
        let mut names = theme_names(&self.themes, &self.settings.size);
        for theme in &self.themes {
            if !names.contains(&theme.name) {
                names.push(theme.name.clone());
            }
        }
        cx.spawn(async move |this, cx| {
            for batch in names.chunks(THUMBNAIL_BATCH) {
                let batch = batch.to_vec();
                let loaded = cx
                    .background_executor()
                    .spawn(async move {
                        batch
                            .into_iter()
                            .map(|name| {
                                let thumbnail = load_thumbnail(&paths::theme_dir(&name).join("preview.png"));
                                (name, thumbnail)
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                let updated = this.update(cx, |this, cx| {
                    for (name, thumbnail) in loaded {
                        this.thumbnails.insert(name, thumbnail.as_ref().map(render_image_from_rgba));
                    }
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn rescan_themes(&mut self, cx: &mut Context<Self>) {
        self.themes = model::scan_all_themes();
        self.load_thumbnails(cx);
        cx.notify();
    }

    fn refresh_own_themes(&mut self, cx: &mut Context<Self>) {
        let known: Vec<&str> = self.themes.iter().filter(|theme| theme.is_own).map(|theme| theme.name.as_str()).collect();
        let present: Vec<String> =
            model::scan_themes(&paths::user_themes_dir()).into_iter().map(|theme| theme.name).collect();
        if known != present {
            self.rescan_themes(cx);
        }
    }

    fn choose_theme_to_add(&mut self, from_folder: bool, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: !from_folder,
            directories: from_folder,
            multiple: false,
            prompt: Some("Add".into()),
        });
        cx.spawn(async move |this, cx| {
            let path = match choice.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Err(error)) => {
                    let _ = this.update(cx, |this, cx| this.show_status(Severity::Error, format!("{error:#}"), cx));
                    None
                }
                _ => None,
            };
            let Some(path) = path else { return };
            let _ = this.update(cx, |this, cx| this.show_status(Severity::Informational, "Adding the theme", cx));
            let result = cx
                .background_executor()
                .spawn(async move { theme_package::import(&path, &paths::user_themes_dir(), &paths::themes_dir()) })
                .await;
            let _ = this.update(cx, |this, cx| this.on_themes_added(result, cx));
        })
        .detach();
    }

    fn show_status(&mut self, severity: Severity, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.status = Some((severity, message.into()));
        cx.notify();
    }

    fn on_themes_added(&mut self, result: anyhow::Result<Vec<ImportedTheme>>, cx: &mut Context<Self>) {
        self.rescan_themes(cx);
        let imported = match result {
            Ok(imported) => imported,
            Err(error) => return self.show_status(Severity::Error, format!("{error:#}"), cx),
        };
        let names = imported.iter().map(|theme| theme.name.as_str()).collect::<Vec<_>>().join(", ");
        let shown = theme_names(&self.themes, &self.settings.size);
        let Some(first) = imported.iter().find(|theme| shown.contains(&theme.name)) else {
            let message = format!("Added {names}, but it is made for another screen size than {}", self.settings.size);
            return self.show_status(Severity::Warning, message, cx);
        };
        self.select_theme(first.name.clone(), cx);
        let warnings: Vec<&str> = imported.iter().flat_map(|theme| &theme.warnings).map(String::as_str).collect();
        match warnings.first() {
            None => self.show_status(Severity::Success, format!("Added {names}. Press Apply to show it on the screen"), cx),
            Some(warning) => {
                let more = if warnings.len() > 1 { format!(" (and {} more)", warnings.len() - 1) } else { String::new() };
                self.show_status(Severity::Warning, format!("Added {names}. {warning}{more}"), cx);
            }
        }
    }

    fn load_preview(&mut self) {
        let path = paths::theme_dir(&self.settings.theme).join("preview.png");
        self.preview = image::open(path).ok().map(|image| render_image_from_rgba(&image.to_rgba8()));
    }

    fn save(&mut self, cx: &mut Context<Self>) -> bool {
        self.collect_selects(cx);
        self.collect_inputs(cx);
        let path = paths::config_file();
        let mut rebuilt = false;
        let result = load_config_file(&path)
            .and_then(|mut file| {
                if self.settings.write_to(&mut file).is_err() && AppConfig::parse(file.text()).is_err() {
                    rebuilt = true;
                    file = ConfigFile::from_text(DEFAULT_CONFIG);
                }
                self.settings.write_to(&mut file)?;
                file.save(&path)
            })
            .and_then(|_| {
                platform::set_autostart(self.autostart, platform::needs_hardware_access(self.settings.hw_sensors))
            });
        match result {
            Ok(()) => {
                let message = if rebuilt {
                    "Settings saved. config.yaml was damaged, so it was rebuilt from defaults with these settings"
                } else {
                    "Settings saved"
                };
                self.status = Some((Severity::Success, message.into()));
                true
            }
            Err(error) => {
                self.status = Some((Severity::Error, format!("{error:#}").into()));
                false
            }
        }
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        if self.save(cx) {
            platform::stop_running_monitor();
            self.status = Some(match platform::start_monitor(platform::needs_hardware_access(self.settings.hw_sensors)) {
                Ok(()) => (Severity::Success, "Applied to the screen".into()),
                Err(error) => (Severity::Error, format!("{error:#}").into()),
            });
        }
        cx.notify();
    }

    fn search_city(&mut self, delay: std::time::Duration, cx: &mut Context<Self>) {
        self.city_search_generation += 1;
        let generation = self.city_search_generation;
        let query = self.city_input.read(cx).value().trim().to_string();
        if self.picked_city.as_deref() == Some(query.as_str()) {
            return;
        }
        self.picked_city = None;
        if query.chars().count() < CITY_SEARCH_MIN_CHARS {
            self.city_results.clear();
            cx.notify();
            return;
        }
        self.collect_selects(cx);
        let language = self.settings.weather_language.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let still_current = this.update(cx, |this, _| this.city_search_generation == generation).unwrap_or(false);
            if !still_current {
                return;
            }
            let result = cx.background_executor().spawn(async move { geocode(&query, &language) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.city_search_generation != generation {
                    return;
                }
                match result {
                    Ok(results) => this.city_results = results,
                    Err(error) => {
                        this.city_results.clear();
                        this.status = Some((Severity::Error, format!("Cannot search cities: {error:#}").into()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn pick_city(&mut self, city: CityResult, window: &mut Window, cx: &mut Context<Self>) {
        self.latitude_input.update(cx, |state, cx| state.set_value(city.latitude.to_string(), window, cx));
        self.longitude_input.update(cx, |state, cx| state.set_value(city.longitude.to_string(), window, cx));
        self.picked_city = Some(city.label.to_string());
        self.city_input.update(cx, |state, cx| state.set_value(city.label.to_string(), window, cx));
        self.city_search_generation += 1;
        self.city_results.clear();
        self.status = Some((Severity::Success, format!("Weather location set to {}", city.label).into()));
        cx.notify();
    }

    fn render_display_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let simulated = self.settings.is_simulated();
        v_flex()
            .child(PageHeader::new("Display").description("Choose your smart screen model and how it connects."))
            .child(
                SettingsSection::titled("Screen")
                    .child(
                        SettingsCard::new("model", "Model")
                            .icon(IconName::LayoutDashboard)
                            .description("Smart screen brand and hardware revision")
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.model_select))),
                    )
                    .child(
                        SettingsCard::new("size", "Size")
                            .icon(IconName::Frame)
                            .description("Screen diagonal; it filters the available themes")
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.size_select))),
                    )
                    .child(
                        SettingsCard::new("com-port", "Connection port")
                            .icon(IconName::Network)
                            .description("Leave on automatic detection unless the screen is not found")
                            .disabled(simulated)
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.com_select).disabled(simulated))),
                    ),
            )
            .child(
                SettingsSection::titled("Appearance")
                    .child(
                        SettingsCard::new("orientation", "Orientation")
                            .icon(IconName::RotateCw)
                            .description("Use reverse if the screen is mounted upside down")
                            .disabled(simulated)
                            .control(
                                div().w(px(CONTROL_WIDTH)).child(Select::new(&self.orientation_select).disabled(simulated)),
                            ),
                    )
                    .child(
                        SettingsCard::new("brightness", "Brightness")
                            .icon(IconName::Sun)
                            .disabled(simulated)
                            .control(
                                h_flex()
                                    .w(px(CONTROL_WIDTH))
                                    .gap(px(spacing::M))
                                    .child(div().flex_1().child(Slider::new(&self.brightness).disabled(simulated)))
                                    .child(div().w(px(40.)).child(Text::body(format!("{}%", self.settings.brightness)))),
                            ),
                    )
                    .child(
                        SettingsCard::new("off-when-locked", "Turn off while the computer is locked")
                            .icon(IconName::EyeOff)
                            .description("Saves the screen from burn-in while you are away")
                            .disabled(simulated)
                            .control(
                                Switch::new("off-when-locked-switch")
                                    .checked(self.settings.off_when_locked)
                                    .disabled(simulated)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.settings.off_when_locked = *checked;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .when(
                        model::shows_brightness_warning(&self.settings.model, &self.settings.size, self.settings.brightness),
                        |section| {
                            section.child(
                                InfoBar::new(Severity::Warning, "High brightness")
                                    .message("Turing 3.5\" screens can get hot above 50%."),
                            )
                        },
                    ),
            )
    }

    fn render_theme_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let [own, modern, legacy] = self.theme_grid();
        let has_own = !own.is_empty();
        let has_modern = !modern.is_empty();
        let has_legacy = !legacy.is_empty();
        let modern_grid = self.render_theme_cards("modern-theme", modern, !has_own, cx);
        let legacy_grid = self.render_theme_cards("legacy-theme", legacy, !has_own && !has_modern, cx);
        let own_grid = self.render_theme_cards("own-theme", own, true, cx);
        let appearance_index = APPEARANCES.iter().position(|item| *item == self.appearance).unwrap_or(0);
        let orientation_index = ORIENTATIONS.iter().position(|item| *item == self.orientation).unwrap_or(0);
        v_flex()
            .child(PageHeader::new("Theme").description(format!(
                "Pick what your screen shows. Themes for {} screens; use the arrow keys in the gallery to browse.",
                self.settings.size
            )))
            .child(
                SettingsSection::new()
                    .child(
                        SettingsCard::new("add-theme", "Add your own theme")
                            .icon(IconName::Plus)
                            .description("Pick a theme ZIP or folder. It appears first, under My themes")
                            .control(
                                h_flex()
                                    .gap(px(spacing::S))
                                    .child(
                                        Button::new("add-theme-zip")
                                            .label("Add ZIP")
                                            .on_click(cx.listener(|this, _, _, cx| this.choose_theme_to_add(false, cx))),
                                    )
                                    .child(
                                        Button::new("add-theme-folder")
                                            .label("Add folder")
                                            .on_click(cx.listener(|this, _, _, cx| this.choose_theme_to_add(true, cx))),
                                    ),
                            ),
                    )
                    .child(
                        SettingsCard::new("theme-editor", "Open theme editor")
                            .icon(IconName::Palette)
                            .description("Preview the selected theme live while you edit its theme.yaml")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let theme = this.settings.theme.clone();
                                if let Err(error) = tsm_core::launch::spawn_with(tsm_core::launch::Mode::ThemeEditor, &[&theme]) {
                                    this.status = Some((Severity::Error, format!("{error:#}").into()));
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        SettingsCard::new("themes-folder", "Open my themes folder")
                            .icon(IconName::FolderOpen)
                            .description("Your own themes are kept here. Delete a folder to remove its theme")
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Err(error) = open_user_themes_folder() {
                                    this.status = Some((Severity::Error, format!("{error:#}").into()));
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .child(
                v_flex()
                    .id("theme-gallery")
                    .track_focus(&self.theme_grid_focus)
                    .on_key_down(cx.listener(Self::on_theme_grid_key))
                    .when(has_own, |gallery| gallery.child(SettingsSection::titled("My themes").child(own_grid)))
                    .when(has_modern, |gallery| {
                        gallery.child(
                            SettingsSection::titled("Modern")
                                .child(
                                    h_flex()
                                        .flex_wrap()
                                        .gap(px(spacing::L))
                                        .pb(px(spacing::S))
                                        .child(
                                            SegmentedControl::new("appearance", APPEARANCES.map(Appearance::label), appearance_index)
                                                .on_select(cx.listener(|this, index: &usize, window, cx| {
                                                    this.theme_grid_focus.focus(window, cx);
                                                    this.set_variant(APPEARANCES[*index], this.orientation, cx);
                                                })),
                                        )
                                        .child(
                                            SegmentedControl::new("orientation", ORIENTATIONS.map(Orientation::label), orientation_index)
                                                .on_select(cx.listener(|this, index: &usize, window, cx| {
                                                    this.theme_grid_focus.focus(window, cx);
                                                    this.set_variant(this.appearance, ORIENTATIONS[*index], cx);
                                                })),
                                        ),
                                )
                                .child(modern_grid),
                        )
                    })
                    .when(has_legacy, |gallery| gallery.child(SettingsSection::titled("Legacy").child(legacy_grid))),
            )
    }

    fn render_theme_preview_panel(&self) -> impl IntoElement {
        let author = self
            .themes
            .iter()
            .find(|theme| theme.name == self.settings.theme)
            .and_then(|theme| theme.author.clone());
        let (preview_width, preview_height) = self
            .preview
            .as_ref()
            .map(|preview| preview.size(0))
            .map(|size| fit_within(size.width.0 as f32, size.height.0 as f32, SIDE_PREVIEW_MAX))
            .unwrap_or_else(|| preview_size(&self.settings.size, SIDE_PREVIEW_MAX));
        v_flex()
            .flex_none()
            .w(px(SIDE_PREVIEW_MAX))
            .mr(px(spacing::XXL))
            .pt(px(spacing::XXL))
            .gap(px(spacing::M))
            .child(Text::caption("Selected theme").tone(Tone::Tertiary))
            .child(ImagePreview::new(self.preview.clone(), preview_width, preview_height))
            .child(
                v_flex()
                    .gap(px(spacing::XS))
                    .child(Text::body_strong(self.settings.theme.clone()))
                    .when_some(author, |column, author| column.child(Text::caption(format!("By {author}")))),
            )
    }

    fn render_theme_cards(
        &self,
        id_prefix: &'static str,
        cards: Vec<ThemeGridCard>,
        measures_columns: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let columns = self.grid_columns.clone();
        let items = cards.into_iter().enumerate().map(|(index, card)| {
            let selected = card.theme == self.settings.theme;
            let thumbnail = self.thumbnails.get(&card.theme);
            let theme = card.theme.clone();
            let extents = self.card_extents.clone();
            let scroll = self.page_scroll.clone();
            let measured_theme = card.theme.clone();
            div()
                .relative()
                .flex_none()
                .child(
                    ThemeCard::new((id_prefix, index), card.title)
                        .image(thumbnail.cloned().flatten())
                        .when(thumbnail.is_none(), |card| card.placeholder("Loading"))
                        .when_some(card.caption, |item, caption| item.caption(caption))
                        .selected(selected)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.theme_grid_focus.focus(window, cx);
                            this.select_theme(theme.clone(), cx);
                        })),
                )
                .child(
                    canvas(
                        move |bounds, _, _| {
                            let scrolled = scroll.offset().y;
                            let extent = CardExtent { top: bounds.top() - scrolled, bottom: bounds.bottom() - scrolled };
                            extents.borrow_mut().insert(measured_theme, extent);
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
        });
        h_flex()
            .relative()
            .w_full()
            .flex_wrap()
            .gap(px(THEME_GRID_GAP))
            .children(items)
            .when(measures_columns, |grid| {
                grid.child(
                    canvas(
                        move |bounds, _, _| {
                            let width = bounds.size.width.as_f32();
                            let fitting = ((width + THEME_GRID_GAP) / (THEME_CARD_WIDTH + THEME_GRID_GAP)).floor();
                            columns.set(fitting.max(1.0) as usize);
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
            })
    }

    fn render_sensors_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let fake_data = matches!(self.settings.hw_sensors, HwSensors::Stub | HwSensors::Static);
        let wants_cpu_temperature = platform::needs_hardware_access(self.settings.hw_sensors);
        let driver_missing = wants_cpu_temperature && !tsm_sensors::is_cpu_driver_installed();
        let starts_without_admin = wants_cpu_temperature && !self.is_admin && !self.autostart;
        v_flex()
            .child(PageHeader::new("Hardware sensors").description("Where readings come from and which network cards to watch."))
            .child(
                SettingsSection::titled("Readings")
                    .child(
                        SettingsCard::new("sensors", "Hardware monitoring")
                            .icon(IconName::Cpu)
                            .description("Fake data is useful to try themes without real sensors")
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.sensors_select))),
                    )
                    .when(driver_missing, |section| {
                        section
                            .child(InfoBar::new(Severity::Warning, "No CPU temperature").message(
                                "Windows needs the free PawnIO driver to read it. Install it, then press Apply.",
                            ))
                            .child(
                                SettingsCard::new("install-pawnio", "Get the PawnIO driver")
                                    .icon(IconName::ExternalLink)
                                    .description("Opens pawnio.eu in your browser")
                                    .on_click(cx.listener(|_, _, _, _| platform::open_url("https://pawnio.eu/"))),
                            )
                    })
                    .when(starts_without_admin, |section| {
                        section.child(
                            InfoBar::new(Severity::Informational, "CPU temperature needs administrator rights").message(
                                "Turn on automatic start to run it without a prompt, otherwise Windows asks for permission each time the monitor starts.",
                            ),
                        )
                    })
                    .when(!cfg!(windows), |section| {
                        section.child(
                            SettingsCard::new("cpu-fan", "CPU fan")
                                .icon(IconName::RefreshCw)
                                .description("Pick the fan that cools your CPU if automatic detection fails")
                                .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.fan_select))),
                        )
                    }),
            )
            .child(
                SettingsSection::titled("Network")
                    .child(
                        SettingsCard::new("ethernet", "Ethernet card")
                            .icon(IconName::Network)
                            .disabled(fake_data)
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.ethernet_select).disabled(fake_data))),
                    )
                    .child(
                        SettingsCard::new("wifi", "Wi-Fi card")
                            .icon(IconName::Globe)
                            .disabled(fake_data)
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.wifi_select).disabled(fake_data))),
                    ),
            )
    }

    fn render_weather_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let results = self.city_results.iter().enumerate().map(|(index, city)| {
            let city = city.clone();
            SettingsCard::new(("city", index), city.label.clone())
                .icon(IconName::Map)
                .description(format!("{:.4}, {:.4}", city.latitude, city.longitude))
                .on_click(cx.listener(move |this, _, window, cx| this.pick_city(city.clone(), window, cx)))
        });
        v_flex()
            .child(PageHeader::new("Weather & ping").description("Only needed by themes that show weather or network latency."))
            .child(
                SettingsSection::titled("Ping").child(
                    SettingsCard::new("ping", "Address to ping")
                        .icon(IconName::Network)
                        .description("IP address or host name, e.g. 8.8.8.8")
                        .control(div().w(px(CONTROL_WIDTH)).child(Input::new(&self.ping_input))),
                ),
            )
            .child(
                SettingsSection::titled("Weather")
                    .child(
                        SettingsCard::new("api-key", "OpenWeatherMap API key")
                            .icon(IconName::Settings2)
                            .description("A free key is enough. A new key can take up to two hours to start working")
                            .control(div().w(px(CONTROL_WIDTH)).child(Input::new(&self.api_key_input).mask_toggle()))
                            .footer(
                                Button::new("get-api-key")
                                    .link()
                                    .label("Get an API key")
                                    .on_click(|_, _, _| platform::open_url("https://home.openweathermap.org/users/sign_up")),
                            ),
                    )
                    .child(
                        SettingsCard::new("city", "Find location by city")
                            .icon(IconName::Search)
                            .description("Start typing a city name and pick it from the suggestions")
                            .control(
                                div().w(px(CONTROL_WIDTH)).child(Input::new(&self.city_input)),
                            ),
                    )
                    .children(results)
                    .child(
                        SettingsCard::new("latitude", "Latitude")
                            .icon(IconName::Map)
                            .control(div().w(px(CONTROL_WIDTH)).child(Input::new(&self.latitude_input))),
                    )
                    .child(
                        SettingsCard::new("longitude", "Longitude")
                            .icon(IconName::Map)
                            .control(div().w(px(CONTROL_WIDTH)).child(Input::new(&self.longitude_input))),
                    )
                    .child(
                        SettingsCard::new("units", "Units")
                            .icon(IconName::Sun)
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.units_select))),
                    )
                    .child(
                        SettingsCard::new("language", "Language")
                            .icon(IconName::Globe)
                            .control(div().w(px(CONTROL_WIDTH)).child(Select::new(&self.language_select))),
                    ),
            )
    }

    fn render_startup_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .child(PageHeader::new("Startup").description("Control when the system monitor runs."))
            .child(
                SettingsSection::new().child(
                    SettingsCard::new("autostart", "Start automatically when I sign in")
                        .icon(IconName::Play)
                        .description(if platform::needs_hardware_access(self.settings.hw_sensors) {
                            "Starts in the background with access to hardware sensors. Windows asks for permission once when you change this"
                        } else {
                            "The system monitor starts in the background and shows its icon in the tray"
                        })
                        .control(
                            Switch::new("autostart-switch")
                                .checked(self.autostart)
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    this.autostart = *checked;
                                    cx.notify();
                                })),
                        ),
                ),
            )
    }
}

impl Render for ConfigureWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette(cx);
        let selected = PAGES.iter().position(|page| *page == self.page).unwrap_or(0);
        let page = match self.page {
            Page::Display => self.render_display_page(cx).into_any_element(),
            Page::Theme => self.render_theme_page(cx).into_any_element(),
            Page::Sensors => self.render_sensors_page(cx).into_any_element(),
            Page::WeatherAndPing => self.render_weather_page(cx).into_any_element(),
            Page::Startup => self.render_startup_page(cx).into_any_element(),
        };
        let _ = window;

        v_flex()
            .size_full()
            .bg(hsla(p.window))
            .text_color(hsla(p.text_primary))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .pt(px(spacing::L))
                    .child(
                        NavigationPane::new(PAGES.iter().map(|page| page.nav_item()).collect(), selected)
                            .header(
                                v_flex()
                                    .child(Text::body_strong("Turing System Monitor"))
                                    .child(Text::caption(format!("Version {}", platform::version())).tone(Tone::Tertiary)),
                            )
                            .on_select(cx.listener(|this, index: &usize, window, cx| {
                                this.page = PAGES[*index];
                                if this.page == Page::Theme {
                                    this.theme_grid_focus.focus(window, cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("page")
                            .track_scroll(&self.page_scroll)
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .px(px(spacing::XXL))
                            .pb(px(spacing::XL))
                            .child(div().max_w(px(1000.)).child(page)),
                    )
                    .when(self.page == Page::Theme, |row| row.child(self.render_theme_preview_panel())),
            )
            .child(
                CommandBar::new()
                    .when_some(self.status.clone(), |bar, (severity, message)| {
                        bar.leading(InfoBar::new(severity, message))
                    })
                    .trailing(
                        Button::new("apply")
                            .primary()
                            .label("Apply")
                            .on_click(cx.listener(|this, _, _, cx| this.apply(cx))),
                    ),
            )
    }
}

fn open_user_themes_folder() -> anyhow::Result<()> {
    let folder = paths::user_themes_dir();
    std::fs::create_dir_all(&folder)?;
    platform::open_folder(&folder)
}

fn theme_names(themes: &[ThemeInfo], size: &str) -> Vec<String> {
    model::themes_for_size(themes, size).into_iter().map(|theme| theme.name.clone()).collect()
}

fn sensors_label(kind: HwSensors) -> &'static str {
    model::HW_SENSORS.iter().find(|(k, _)| *k == kind).map(|(_, label)| *label).unwrap_or("Automatic")
}

fn label_for(map: &[(&str, &'static str)], key: &str) -> &'static str {
    map.iter().find(|(k, _)| *k == key).map(|(_, label)| *label).unwrap_or(map[0].1)
}

fn fan_choices() -> Vec<String> {
    let fans = tsm_sensors::list_fans();
    std::iter::once(AUTOMATIC_DETECTION.to_owned())
        .chain(fans.into_iter().map(|fan| {
            format!("{}/{} ({:.0}% - {:.0} RPM)", fan.controller, fan.label, fan.percent, fan.rpm)
        }))
        .collect()
}

fn load_thumbnail(path: &std::path::Path) -> Option<image::RgbaImage> {
    let width = (THEME_THUMBNAIL_WIDTH * THUMBNAIL_PIXEL_SCALE) as u32;
    let height = (THEME_THUMBNAIL_HEIGHT * THUMBNAIL_PIXEL_SCALE) as u32;
    Some(image::open(path).ok()?.thumbnail(width, height).to_rgba8())
}

fn scroll_into_view(scroll: &ScrollHandle, extent: CardExtent) {
    let viewport = scroll.bounds();
    let offset = scroll.offset();
    let margin = px(spacing::L);
    let (top, bottom) = (extent.top + offset.y, extent.bottom + offset.y);
    let target = if top < viewport.top() {
        offset.y + (viewport.top() - top) + margin
    } else if bottom > viewport.bottom() {
        offset.y - (bottom - viewport.bottom()) - margin
    } else {
        return;
    };
    scroll.set_offset(point(offset.x, target.clamp(-scroll.max_offset().y, px(0.))));
}

fn preview_size(ui_size: &str, max_side: f32) -> (f32, f32) {
    let theme_size = model::theme_sizes_for(ui_size).first().copied().unwrap_or("3.5\"");
    let (width, height) = tsm_core::theme::display_size_pixels(theme_size).unwrap_or((320, 480));
    fit_within(width as f32, height as f32, max_side)
}

fn fit_within(width: f32, height: f32, max_side: f32) -> (f32, f32) {
    let scale = (max_side / width.max(height)).min(1.0);
    (width * scale, height * scale)
}

fn geocoding_language(weather_language: &str) -> &str {
    match weather_language {
        "ua" => "uk",
        "cz" => "cs",
        "kr" => "ko",
        "la" => "lv",
        "se" => "sv",
        "zh_cn" | "zh_tw" => "zh",
        "pt_br" => "pt",
        other => other,
    }
}

fn geocode(city: &str, weather_language: &str) -> anyhow::Result<Vec<CityResult>> {
    let response: serde_json::Value = tsm_core::http::agent(true)
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query("name", city)
        .query("count", "8")
        .query("language", geocoding_language(weather_language))
        .query("format", "json")
        .call()?
        .body_mut()
        .read_json()?;
    let entries = response["results"].as_array().cloned().unwrap_or_default();
    Ok(entries
        .into_iter()
        .filter_map(|entry| {
            let parts: Vec<String> = ["name", "admin1", "country"]
                .iter()
                .filter_map(|key| entry[*key].as_str().map(str::to_owned))
                .collect();
            Some(CityResult {
                label: parts.join(", ").into(),
                latitude: entry["latitude"].as_f64()?,
                longitude: entry["longitude"].as_f64()?,
            })
        })
        .collect())
}

const DEFAULT_CONFIG: &str = include_str!("../../../config.yaml");
