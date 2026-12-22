// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use image::RgbImage;
use serde_yaml_ng::Value;
use tsm_core::theme::ValueExt;
use tsm_core::{AppConfig, Theme, paths};

use crate::preview::render_theme_preview;

const DEFAULT_CONFIG: &str = include_str!("../../../config.yaml");
const THEME_DEFAULTS: &str = include_str!("../../../res/themes/default.yaml");
const THEME_EXAMPLE: &str = include_str!("../../../res/themes/theme_example.yaml");
const UNDOCUMENTED_KEYS: [&str; 9] = [
    "BACKGROUND_COLOR",
    "BAR_BACKGROUND_COLOR",
    "BAR_DECORATION",
    "BAR_IMAGE",
    "BAR_IMAGE_CAP",
    "CUSTOM_BBOX",
    "DRAW_BAR_BACKGROUND",
    "MIN_SIZE",
    "TEXT_OFFSET",
];
const SCRIPT_EXTENSIONS: [&str; 8] = ["py", "js", "ps1", "bat", "cmd", "sh", "exe", "dll"];
const MAX_SEARCH_DEPTH: usize = 6;
const MAX_THEMES_PER_PACKAGE: usize = 20;
const FONT_SEARCH_LEVELS: usize = 3;

#[derive(Debug, Default)]
pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub preview: Option<RgbImage>,
}

#[derive(Debug)]
pub struct ImportedTheme {
    pub name: String,
    pub warnings: Vec<String>,
}

pub struct ThemeSource {
    root: PathBuf,
    fallback_name: String,
    staging: Option<PathBuf>,
}

impl Drop for ThemeSource {
    fn drop(&mut self) {
        if let Some(staging) = &self.staging {
            let _ = std::fs::remove_dir_all(staging);
        }
    }
}

impl ThemeSource {
    pub fn open(path: &Path) -> Result<Self> {
        let name_of = |name: Option<&std::ffi::OsStr>| name.map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        if path.is_dir() {
            return Ok(Self { root: path.to_path_buf(), fallback_name: name_of(path.file_name()), staging: None });
        }
        if !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("zip")) {
            bail!("Choose a .zip file or a theme folder");
        }
        let staging = unique_temp_dir("tsm-theme");
        let source = Self {
            root: staging.join("content"),
            fallback_name: name_of(path.file_stem()),
            staging: Some(staging.clone()),
        };
        std::fs::create_dir_all(&source.root).with_context(|| format!("Cannot create {}", source.root.display()))?;
        std::fs::copy(path, staging.join("theme.zip")).with_context(|| format!("Cannot read {}", path.display()))?;
        extract_zip(&staging)?;
        Ok(source)
    }

    pub fn theme_folders(&self) -> Result<Vec<PathBuf>> {
        let mut folders = Vec::new();
        find_theme_folders(&self.root, 0, &mut folders);
        folders.sort();
        if folders.is_empty() {
            bail!("No theme found: there is no theme.yaml inside");
        }
        if folders.len() > MAX_THEMES_PER_PACKAGE {
            bail!("Found {} themes. Choose the folder of one theme", folders.len());
        }
        Ok(folders)
    }

    fn theme_name(&self, folder: &Path) -> String {
        let name = if folder == self.root {
            self.fallback_name.clone()
        } else {
            folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
        };
        if name.trim().is_empty() { "My theme".to_owned() } else { name.trim().to_owned() }
    }

    fn scripts(&self) -> Vec<String> {
        let mut scripts = Vec::new();
        find_scripts(&self.root, 0, &mut scripts);
        scripts
    }
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.as_nanos()).unwrap_or_default();
    std::env::temp_dir().join(format!("{prefix}-{}-{nanos}", std::process::id()))
}

#[cfg(windows)]
fn unzip_command() -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut command = Command::new(Path::new(&system_root).join("System32").join("tar.exe"));
    command.args(["-xf", "theme.zip", "-C", "content"]).creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
fn unzip_command() -> Command {
    let mut command = Command::new("unzip");
    command.args(["-q", "theme.zip", "-d", "content"]);
    command
}

fn extract_zip(staging: &Path) -> Result<()> {
    let output = unzip_command().current_dir(staging).output().context("Cannot unpack the ZIP file")?;
    if !output.status.success() {
        bail!("Cannot unpack the ZIP file: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(())
}

fn entries(folder: &Path) -> Vec<(PathBuf, std::fs::FileType)> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| Some((entry.path(), entry.file_type().ok()?)))
        .collect()
}

fn find_theme_folders(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    if folder.join("theme.yaml").is_file() {
        found.push(folder.to_path_buf());
        return;
    }
    if depth == MAX_SEARCH_DEPTH {
        return;
    }
    for (path, kind) in entries(folder) {
        if kind.is_dir() {
            find_theme_folders(&path, depth + 1, found);
        }
    }
}

fn find_scripts(folder: &Path, depth: usize, found: &mut Vec<String>) {
    for (path, kind) in entries(folder) {
        if kind.is_dir() && depth < MAX_SEARCH_DEPTH {
            find_scripts(&path, depth + 1, found);
        } else if kind.is_file() && has_extension(&path, &SCRIPT_EXTENSIONS) {
            found.push(path.file_name().unwrap_or_default().to_string_lossy().into_owned());
        }
    }
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension().is_some_and(|extension| extensions.iter().any(|known| extension.eq_ignore_ascii_case(known)))
}

fn is_plain_relative(path: &str) -> bool {
    Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
}

fn copy_folder(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("Cannot create {}", to.display()))?;
    for (path, kind) in entries(from) {
        let target = to.join(path.file_name().unwrap_or_default());
        if kind.is_dir() {
            copy_folder(&path, &target)?;
        } else if kind.is_file() && !has_extension(&path, &SCRIPT_EXTENSIONS) {
            std::fs::copy(&path, &target).with_context(|| format!("Cannot copy {}", path.display()))?;
        }
    }
    Ok(())
}

fn bundle_missing_fonts(original: &Path, theme: &Theme) -> Result<()> {
    for font in theme.missing_fonts().into_iter().filter(|font| is_plain_relative(font)) {
        let file_name = Path::new(&font).file_name().unwrap_or_default();
        let source = original.ancestors().take(FONT_SEARCH_LEVELS + 1).find_map(|folder| {
            [folder.join("fonts").join(&font), folder.join("fonts").join(file_name)].into_iter().find(|path| path.is_file())
        });
        if let Some(source) = source {
            let target = theme.dir.join("fonts").join(&font);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&source, &target).with_context(|| format!("Cannot copy {}", source.display()))?;
        }
    }
    Ok(())
}

fn free_name(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(name) {
        return name.to_owned();
    }
    (2..).map(|number| format!("{name} {number}")).find(|candidate| !is_taken(candidate)).unwrap_or_else(|| name.to_owned())
}

pub fn import(source: &Path, user_themes: &Path, bundled_themes: &Path) -> Result<Vec<ImportedTheme>> {
    let package = ThemeSource::open(source)?;
    let scripts = package.scripts();
    let mut imported = Vec::new();
    for folder in package.theme_folders()? {
        let original_name = package.theme_name(&folder);
        let name = free_name(&original_name, |name| user_themes.join(name).exists() || bundled_themes.join(name).exists());
        let target = user_themes.join(&name);
        match import_folder(&folder, &target, bundled_themes, &scripts) {
            Ok(warnings) => imported.push(ImportedTheme { name, warnings }),
            Err(error) => {
                let _ = std::fs::remove_dir_all(&target);
                bail!("Theme {original_name} cannot be added: {error:#}");
            }
        }
    }
    Ok(imported)
}

fn import_folder(folder: &Path, target: &Path, bundled_themes: &Path, scripts: &[String]) -> Result<Vec<String>> {
    copy_folder(folder, target)?;
    let theme = Theme::load_dir(target, bundled_themes)?;
    bundle_missing_fonts(folder, &theme)?;
    let mut report = check_folder(target, bundled_themes);
    if !report.errors.is_empty() {
        bail!("{}", report.errors.join("; "));
    }
    if let Some(preview) = &report.preview {
        preview.save(theme.preview_file()).context("Cannot save the preview")?;
    }
    if !scripts.is_empty() {
        report.warnings.insert(0, script_warning(scripts));
    }
    Ok(report.warnings)
}

fn script_warning(scripts: &[String]) -> String {
    format!("{} will not run: a theme is only theme.yaml, images and fonts", scripts.join(", "))
}

pub fn check(source: &Path, bundled_themes: &Path) -> Result<Vec<(String, Report)>> {
    let package = ThemeSource::open(source)?;
    let scripts = package.scripts();
    let mut reports: Vec<(String, Report)> = package
        .theme_folders()?
        .into_iter()
        .map(|folder| (package.theme_name(&folder), check_folder(&folder, bundled_themes)))
        .collect();
    if !scripts.is_empty()
        && let Some((_, report)) = reports.first_mut()
    {
        report.errors.push(script_warning(&scripts));
    }
    Ok(reports)
}

pub fn check_folder(folder: &Path, bundled_themes: &Path) -> Report {
    let mut report = Report::default();
    let theme = match Theme::load_dir(folder, bundled_themes) {
        Ok(theme) => theme,
        Err(error) => {
            report.errors.push(format!("{error:#}"));
            return report;
        }
    };
    if !theme.has_valid_display_size() {
        report.errors.push("DISPLAY_SIZE is missing or unknown. For a 3.5 inch screen write DISPLAY_SIZE: 3.5\"".to_owned());
        return report;
    }
    for font in theme.missing_fonts() {
        report.warnings.push(format!("Font {font} is missing. Put it in the fonts folder of the theme"));
    }
    check_images(&theme, &mut report);
    check_keys(&theme, &mut report);
    check_layout(&theme, &mut report);
    if report.errors.is_empty() {
        render_preview(theme, &mut report);
    }
    report
}

fn screen_size(theme: &Theme) -> (i64, i64) {
    let (width, height) = theme.size_pixels();
    let (width, height) = (i64::from(width), i64::from(height));
    if theme.orientation(false).is_landscape() == (width > height) { (width, height) } else { (height, width) }
}

fn check_images(theme: &Theme, report: &mut Report) {
    let (width, height) = screen_size(theme);
    let backgrounds = theme.referenced(&["BACKGROUND_IMAGE"]);
    for name in theme.referenced(&["BACKGROUND_IMAGE", "BAR_IMAGE", "PATH"]) {
        match image::image_dimensions(theme.file(&name)) {
            Err(error) => report.errors.push(format!("Image {name} cannot be opened: {error}")),
            Ok((actual_width, actual_height)) => {
                let is_smaller = i64::from(actual_width) < width || i64::from(actual_height) < height;
                if backgrounds.contains(&name) && is_smaller {
                    report.warnings.push(format!(
                        "Background {name} is {actual_width}x{actual_height}, the screen needs {width}x{height}"
                    ));
                }
            }
        }
    }
}

fn collect_keys(value: &Value, keys: &mut BTreeSet<String>) {
    if let Value::Mapping(entries) = value {
        for (key, child) in entries {
            keys.extend(key.as_str().map(str::to_owned));
            collect_keys(child, keys);
        }
    }
}

fn check_keys(theme: &Theme, report: &mut Report) {
    let parse = |text: &str| serde_yaml_ng::from_str::<Value>(text).unwrap_or_default();
    let (defaults, example) = (parse(THEME_DEFAULTS), parse(THEME_EXAMPLE));
    let mut known: BTreeSet<String> = UNDOCUMENTED_KEYS.map(str::to_owned).into();
    collect_keys(&defaults, &mut known);
    collect_keys(&example, &mut known);
    let mut unknown = BTreeSet::new();
    find_unknown(theme.stats(), &[&defaults["STATS"], &example["STATS"]], &known, "STATS", &mut unknown);
    report.warnings.extend(unknown.into_iter().map(|path| format!("{path} is not supported and does nothing")));
}

fn find_unknown(value: &Value, schemas: &[&Value], known: &BTreeSet<String>, path: &str, unknown: &mut BTreeSet<String>) {
    let Value::Mapping(entries) = value else {
        return;
    };
    for (key, child) in entries {
        let Some(key) = key.as_str().filter(|key| *key != "CUSTOM") else {
            continue;
        };
        let child_path = format!("{path}.{key}");
        let child_schemas: Vec<&Value> = schemas.iter().map(|schema| &schema[key]).filter(|schema| !schema.is_null()).collect();
        let is_known = if child.is_mapping() { !child_schemas.is_empty() } else { known.contains(key) };
        if is_known {
            find_unknown(child, &child_schemas, known, &child_path, unknown);
        } else {
            unknown.insert(child_path);
        }
    }
}

struct Area {
    path: String,
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
}

impl Area {
    fn overlaps(&self, other: &Area) -> bool {
        self.left < other.right && other.left < self.right && self.top < other.bottom && other.top < self.bottom
    }
}

fn collect_areas(value: &Value, path: &str, areas: &mut Vec<Area>) {
    let Value::Mapping(entries) = value else {
        return;
    };
    if let Some(show) = entries.get("SHOW") {
        let (width, height) = (value["WIDTH"].i64_or(0), value["HEIGHT"].i64_or(0));
        let is_top_left = matches!(value["ANCHOR"].str_or("lt"), "lt" | "la");
        if show.bool_or(false) && width > 0 && height > 0 && is_top_left {
            let (left, top) = (value["X"].i64_or(0), value["Y"].i64_or(0));
            areas.push(Area { path: path.to_owned(), left, top, right: left + width, bottom: top + height });
        }
        return;
    }
    for (key, child) in entries {
        if let Some(key) = key.as_str() {
            collect_areas(child, &format!("{path}.{key}"), areas);
        }
    }
}

fn check_layout(theme: &Theme, report: &mut Report) {
    let (width, height) = screen_size(theme);
    let mut areas = Vec::new();
    collect_areas(theme.stats(), "STATS", &mut areas);
    for (index, area) in areas.iter().enumerate() {
        if area.left < 0 || area.top < 0 || area.right > width || area.bottom > height {
            report.warnings.push(format!("{} goes past the {width}x{height} screen", area.path));
        }
        for other in areas[index + 1..].iter().filter(|other| area.overlaps(other)) {
            report.warnings.push(format!("{} and {} overlap and will erase each other", area.path, other.path));
        }
    }
}

fn render_preview(theme: Theme, report: &mut Report) {
    let scratch = unique_temp_dir("tsm-preview").with_extension("png");
    let rendered = AppConfig::parse(DEFAULT_CONFIG)
        .context("Built-in configuration is invalid")
        .and_then(|config| render_theme_preview(&config, Arc::new(theme), &scratch));
    let _ = std::fs::remove_file(&scratch);
    match rendered {
        Ok(preview) => report.preview = Some(preview),
        Err(error) => report.errors.push(format!("The theme cannot be drawn: {error:#}")),
    }
}

pub fn run_check(arguments: &[String]) -> bool {
    let Some(source) = arguments.first() else {
        println!("Usage: --check-theme <theme folder or .zip> [preview.png]");
        return false;
    };
    let reports = match check(Path::new(source), &paths::themes_dir()) {
        Ok(reports) => reports,
        Err(error) => {
            println!("ERROR: {error:#}");
            return false;
        }
    };
    let mut passed = true;
    for (index, (name, report)) in reports.iter().enumerate() {
        println!("Theme: {name}");
        for error in &report.errors {
            println!("  ERROR: {error}");
        }
        for warning in &report.warnings {
            println!("  WARNING: {warning}");
        }
        if report.errors.is_empty() && report.warnings.is_empty() {
            println!("  OK");
        }
        passed &= report.errors.is_empty();
        if let (Some(output), Some(preview)) = (arguments.get(1), &report.preview) {
            let output = numbered(Path::new(output), index);
            match preview.save(&output) {
                Ok(()) => println!("  Preview: {}", output.display()),
                Err(error) => {
                    println!("  ERROR: Cannot write {}: {error}", output.display());
                    passed = false;
                }
            }
        }
    }
    passed
}

fn numbered(output: &Path, index: usize) -> PathBuf {
    if index == 0 {
        return output.to_path_buf();
    }
    let stem = output.file_stem().unwrap_or_default().to_string_lossy();
    output.with_file_name(format!("{stem}-{}.png", index + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundled() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../res/themes")
    }

    struct Workspace(PathBuf);

    impl Workspace {
        fn new(name: &str) -> Self {
            let folder = unique_temp_dir(&format!("tsm-test-{name}"));
            std::fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn write_theme(&self, folder: &str, font: &str) -> PathBuf {
            let theme = self.0.join(folder);
            std::fs::create_dir_all(&theme).unwrap();
            RgbImage::new(320, 480).save(theme.join("background.png")).unwrap();
            let yaml = format!(
                "display:\n  DISPLAY_SIZE: 3.5\"\n  DISPLAY_ORIENTATION: portrait\nSTATS:\n  CPU:\n    PERCENTAGE:\n      INTERVAL: 1\n      TEXT:\n        SHOW: true\n        X: 10\n        Y: 10\n        WIDTH: 80\n        HEIGHT: 30\n        FONT: {font}\n        FONT_SIZE: 20\n        FONT_COLOR: 255, 255, 255\n        BACKGROUND_IMAGE: background.png\n"
            );
            std::fs::write(theme.join("theme.yaml"), yaml).unwrap();
            theme
        }
    }

    impl Drop for Workspace {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn imports_a_nested_theme_with_its_font_and_skips_scripts() {
        let workspace = Workspace::new("nested");
        workspace.write_theme("download/res/themes/Spiky", "spiky/Spiky.ttf");
        let fonts = workspace.0.join("download/res/fonts/spiky");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::copy(bundled().join("../fonts/roboto/Roboto-Bold.ttf"), fonts.join("Spiky.ttf")).unwrap();
        std::fs::write(workspace.0.join("download/start.py"), "").unwrap();
        RgbImage::new(1, 1).save(workspace.0.join("download/res/themes/Spiky/preview.png")).unwrap();

        let own = workspace.0.join("own");
        let imported = import(&workspace.0.join("download"), &own, &bundled()).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].name, "Spiky");
        assert_eq!(imported[0].warnings.len(), 1, "{:?}", imported[0].warnings);
        assert!(imported[0].warnings[0].contains("start.py"));
        assert!(own.join("Spiky/fonts/spiky/Spiky.ttf").is_file());
        assert_eq!(image::image_dimensions(own.join("Spiky/preview.png")).unwrap(), (320, 480));

        let again = import(&workspace.0.join("download"), &own, &bundled()).unwrap();
        assert_eq!(again[0].name, "Spiky 2");
    }

    #[test]
    fn broken_theme_leaves_nothing_behind() {
        let workspace = Workspace::new("broken");
        let theme = workspace.write_theme("Broken", "roboto/Roboto-Bold.ttf");
        std::fs::remove_file(theme.join("background.png")).unwrap();
        let own = workspace.0.join("own");
        assert!(import(&theme, &own, &bundled()).is_err());
        assert!(!own.join("Broken").exists());
    }

    #[test]
    fn reports_missing_fonts_unknown_keys_and_overlaps() {
        let workspace = Workspace::new("report");
        let theme = workspace.write_theme("Odd", "nowhere/Nothing.ttf");
        let mut yaml = std::fs::read_to_string(theme.join("theme.yaml")).unwrap();
        yaml.push_str("        GLOW: 5\n      GRAPH:\n        SHOW: true\n        X: 10\n        Y: 39\n        WIDTH: 311\n        HEIGHT: 10\n        BACKGROUND_IMAGE: background.png\n    POWER:\n      TEXT:\n        SHOW: true\n");
        std::fs::write(theme.join("theme.yaml"), yaml).unwrap();
        let report = check_folder(&theme, &bundled());
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        for expected in ["Nothing.ttf", "TEXT.GLOW", "CPU.POWER", "goes past", "erase each other"] {
            assert!(report.warnings.iter().any(|warning| warning.contains(expected)), "{expected}: {:?}", report.warnings);
        }
    }

    #[cfg(windows)]
    #[test]
    fn imports_a_zip_named_after_the_file() {
        let workspace = Workspace::new("zip");
        let theme = workspace.write_theme("source", "roboto/Roboto-Bold.ttf");
        let archive = workspace.0.join("Кактус.zip");
        let status = Command::new("C:\\Windows\\System32\\tar.exe")
            .args(["-a", "-cf", "../plain.zip", "theme.yaml", "background.png"])
            .current_dir(&theme)
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::rename(workspace.0.join("plain.zip"), &archive).unwrap();
        let imported = import(&archive, &workspace.0.join("own"), &bundled()).unwrap();
        assert_eq!(imported[0].name, "Кактус");
        assert!(imported[0].warnings.is_empty(), "{:?}", imported[0].warnings);
    }

    #[test]
    fn modern_themes_use_only_supported_keys() {
        for name in Theme::list(&bundled()) {
            let theme = Theme::load_from(&bundled(), &name).unwrap();
            if theme.data["collection"].as_str() != Some("modern") {
                continue;
            }
            let mut report = Report::default();
            check_images(&theme, &mut report);
            check_keys(&theme, &mut report);
            assert!(report.errors.is_empty() && report.warnings.is_empty(), "{name}: {:?} {:?}", report.errors, report.warnings);
        }
    }
}
