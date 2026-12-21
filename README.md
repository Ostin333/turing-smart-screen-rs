# Turing System Monitor (Rust)

A Rust rewrite of [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python). It shows CPU, GPU, memory, network and disk activity on small USB-C screens (Turing, XuanFang, Kipye, WeAct).

This is a private, independent fork. It will not be merged back into the upstream Python repository.

The `res/` folder (themes, fonts, icons) and `config.yaml` use the same format as the Python version. All upstream themes work without changes. The upstream theme example images and unused CJK and emoji fonts are left out to keep the repository small.

The 49 themes of the official TURZX software for the 3.5" screen are included as well (author `TURZX` in the theme list). Their artwork comes from the vendor app, through the images the Python project extracted; the layouts were rebuilt by hand to match the vendor screenshots. Values that the app has no sensor for (volume, disk temperature, per-core clocks) are left empty.

On top of that come 62 new modern designs, eight of them with weather, each in dark and light, landscape and portrait (248 themes), and a guide for making your own. See [Themes](#themes).

![tm-landscape theme on a 3.5" screen](docs/screenshots/display-tm-landscape.png)

*The `tm-landscape` theme with live data. It uses a pure black background to limit burn-in, and shows disk read and write speeds in real time.*

## Install

1. Open the [Releases](https://github.com/Ostin333/turing-smart-screen-rs/releases) page and download `TuringSystemMonitor-Setup-<version>.exe`.
2. Run it. Choose where to install it (by default a folder in your user profile, so no administrator rights are needed) and tick whether you want a shortcut in the Start menu and on the desktop.
3. At the end the app opens. Pick your screen model and theme, then press **Apply**. The screen updates right away; close the window when you are done.
4. To start the monitor with Windows, turn on **Start automatically when I sign in** on the Startup page.

The app then lives in the tray, next to the clock. Right-click its icon to open **Settings**, the **Theme editor**, or **Exit**.

To update, run the setup of a newer version. Your settings are kept. To remove the app, use **Settings → Apps → Installed apps** in Windows.

CPU temperature needs administrator rights and the [PawnIO](https://pawnio.eu/) driver. If the driver is missing, the setup offers to download it from its official release and install it; Windows asks for permission once. Without them the monitor still runs and shows everything else.

If you prefer not to install anything, download `TuringSystemMonitor-<version>-portable.zip` instead, unpack it anywhere and run `TuringSystemMonitor.exe`.

## One app

Everything is in a single `TuringSystemMonitor.exe` with a single **Turing System Monitor** shortcut.

- **Opening the app** shows the settings window: screen model, theme, sensors, weather, ping and startup. If the monitor is not running yet, it starts too. Closing the window without saving leaves the monitor as it was.
- **The monitor** keeps running in the background with an icon in the tray. Right-click it for **Settings**, **Theme editor** and **Exit**.
- **The theme editor** shows a live preview of a theme and reloads each time `theme.yaml` is saved. Open it from the tray menu or with **Open theme editor** on the Theme page of the settings.

For scripts: `TuringSystemMonitor.exe` alone runs the monitor (or opens the settings if it already runs), `--settings` opens the settings and `--theme-editor [theme]` opens the theme editor.

![Configuration window](docs/screenshots/configure.png)

![Theme editor](docs/screenshots/theme-editor.png)

Both windows use a shared Windows 11 (Fluent) design system built on GPUI and gpui-kit.

## What is new compared to the Python version

- **Disk throughput.** Themes can show disk read and write speeds (`STATS.DISK.READ` and `STATS.DISK.WRITE`, each with `TEXT` and `LINE_GRAPH`), not only used space.
- **Screen off while locked.** With `OFF_WHEN_LOCKED: true`, the screen turns off on Win+L and back on when you unlock. It can be enabled on the Display page of the settings window.
- **Recovery after sleep.** After the computer wakes up, every value is drawn again right away. GPU readings recover on their own.
- **Fewer writes to the screen.** A value is sent to the screen only when it changes.
- **CPU temperature through LibreHardwareMonitor.** The helper is restarted if it stops, and it closes together with the monitor. It needs administrator rights and the [PawnIO](https://pawnio.eu/) driver.
- **Autostart** through a scheduled task with access to the hardware sensors. It is set on the Startup page of the settings window.
- **Log rotation.** `log.log` is moved to `log.log.1` when it reaches 1 MB.
- **Many new themes.** 62 modern designs, eight of them with weather and a clock, for the 3.5" screen, each in four variants (dark and light, landscape and portrait), plus the 49 TURZX themes. See [Themes](#themes).
- **Theme picker with previews.** The Theme page of the settings shows a grid of thumbnails split into Modern and Legacy, with Dark/Light and Landscape/Portrait toggles for the modern ones. Arrow keys move through the grid.
- **Network total.** `STATS.NET.ALL` shows the sum of the Wi-Fi and Ethernet cards, so a theme works on either connection.

## Disk throughput in a theme

```yaml
STATS:
  DISK:
    INTERVAL: 3
    READ:
      TEXT:
        SHOW: True
        X: 242
        Y: 274
        FONT: roboto-mono/RobotoMono-Regular.ttf
        FONT_SIZE: 16
        FONT_COLOR: 175, 175, 175
        BACKGROUND_IMAGE: background.png
      LINE_GRAPH:
        SHOW: True
        X: 244
        Y: 170
        WIDTH: 106
        HEIGHT: 72
        MIN_VALUE: 0
        MAX_VALUE: 50000000
        AUTOSCALE: True
        LINE_COLOR: 90, 200, 120
        BACKGROUND_IMAGE: background.png
    WRITE:
      ...
```

The speed is the sum over all disks, in bytes per second. `MAX_VALUE` is used when `AUTOSCALE` is off.

## Themes

The 3.5" screen gets 62 modern designs, each in a dark and a light version, for landscape and portrait mounting:

| Design | Style |
|---|---|
| Fluent | Windows 11: Mica cards with Task Manager style graphs |
| Glass | macOS: frosted widgets over a colorful wallpaper, load rings |
| Mono | Monospace rows with one accent color and history graphs |
| Paper | Soft cards with progress bars and sparklines |
| Aurora | Large typography over a northern-lights gradient |
| Bento | Bento grid with a large CPU graph and small rings |
| Gauge | Half-circle speedometers |
| Retro | Amber terminal with a pixel font and scanlines |
| Neon | Glowing outlines with a graph in every card |
| Material | Material You tonal cards with 270° gauges |
| Equalizer | Tall vertical bars |
| Blueprint | Technical drawing with a grid and a table |
| E-Ink | High-contrast monochrome with wide bars |
| Sage | Dotted rings in muted green |
| Sunset | Warm gradient with large thin numbers |
| tm-landscape | Outlined line graphs for every value |
| Swiss | Swiss typographic grid with huge numbers and a red accent |
| Cockpit | Aircraft instrument panel with vertical tape gauges |
| Holo | Sci-fi HUD with segmented dials and cut-corner frames |
| Pastel | Candy-colored pill tiles |
| Carbon | Racing telemetry on carbon fibre or brushed aluminium |
| Orbit | CPU as a sun, GPU and memory as planets on their orbits |
| Circuit | Circuit board with chips, traces and connectors |
| Brutal | Neo-brutalism: flat bright cards, thick borders, hard shadows |
| Stripe | Dense list of thin full-width bars |
| Zen | Japandi: an ink-brush circle and lots of empty space |
| Terminal | Code editor with syntax-colored values and a status bar |
| Flipboard | Split-flap departure board with a clock |
| Scope | Oscilloscope with live traces for CPU, GPU and memory |
| Nixie | Glowing glass tubes on wood or ivory |
| Cassette | Cassette tape with the reels as CPU and GPU gauges |
| Vinyl | Turntable with the CPU load in the grooves |
| Ocean | Section through the sea with load bars hanging from buoys |
| Forest | Misty pine layers at night or in morning fog |
| Topo | Contour map with a legend |
| Sakura | Blossoming branch, large clock and empty space |
| Glacier | Low-poly ice split into shards |
| Bauhaus | Geometric poster in primary colors |
| Memphis | Playful 80s shapes, squiggles and confetti |
| Comic | Comic panels with halftone dots and speech bubbles |
| Origami | Folded paper sheets and a paper plane |
| Deco | Art deco gold fans and stepped frames |
| Neumorph | Soft raised and pressed surfaces with one accent |
| Clay | Puffy candy-colored shapes |
| Boarding | Boarding pass with a barcode and a tear-off stub |
| Receipt | Thermal paper receipt with dotted leaders |
| Tiles | Mosaic of solid color tiles with heavy type |
| Rings | Concentric load arcs around a clock |
| Lunar | Large cratered moon with a thin clock |
| Constellation | Antique star atlas with stats as named stars |
| Radar | Radar scope with target labels |
| Subway | Transit map where the lines are load bars |
| Chalk | Chalkboard, or a whiteboard in the light version |
| Mosaic | Stained glass around clear panes |

Eight more add the weather, a clock and the date:

| Design | Style |
|---|---|
| Skyline | City skyline under a day or night sky |
| Forecast | Weather app: a large temperature card and stat cards |
| Horizon | Sun on the horizon with a huge thin clock |
| Widget | Phone home screen widgets with ring gauges |
| Almanac | Desk calendar page with a ledger and weather notes |
| Dunes | Flat desert dunes with the clock inside a giant sun or moon |
| Gazette | Newspaper front page with a weather box |
| Hardware | Drawn CPU, graphics card and memory icons with load bars |

Every one shows CPU, GPU and memory load with temperature; most also show network upload/download and disk read/write (calm designs such as Zen, Sakura and Lunar keep only the essentials). The weather themes need a free OpenWeatherMap API key, entered on the Weather & ping page of the settings, where you can also find your city by name; without a key they show "No weather API key" in place of the weather. The upstream themes and the TURZX themes stay available under Legacy.

### Making your own theme

Copy a theme folder in `res/themes`, edit its `theme.yaml` and `background.png`, and watch the result live in the theme editor. Keys are described in `res/themes/theme_example.yaml`.

The repository also has a [Claude Code](https://claude.com/claude-code) skill for theme work, [`.claude/skills/theme-authoring/SKILL.md`](.claude/skills/theme-authoring/SKILL.md). It holds the rules the renderer enforces (fonts, padding, units, radials, bars, overlap), the metadata that groups variants (`collection: modern`, `family`, `appearance`), and a checklist. With Claude Code open in the repository, ask for a new theme or a fix to an existing one and the skill is used automatically. It works without Claude Code too, as a written guide. `scripts/compare-theme.ps1 -Theme "<name>"` renders a theme with sample values, updates its `preview.png` and saves a side-by-side comparison with a reference image.

## Build

Install [Rust](https://rustup.rs/) and the Visual Studio Build Tools with the C++ workload, then:

```powershell
cargo build --release
cargo test --workspace
```

The app is `target/release/TuringSystemMonitor.exe`.

To build the installer, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`), then:

```powershell
./scripts/build-installer.ps1 -Version 0.1.0
./scripts/package.ps1 -Version 0.1.0
```

Both files are written to `dist/`: the setup and the portable zip.

## Publishing a release

Push a version tag. GitHub Actions then tests and builds the app, and attaches the setup and the portable zip to a new release:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

The same workflow can be started by hand from the Actions tab. That run stores both files as a build artifact and does not create a release.

## Layout

- `crates/tsm-core`: paths, `config.yaml`, themes (merged with `res/themes/default.yaml`), colors, logging
- `crates/tsm-lcd`: `LcdComm` drivers for each display revision, and the drawing primitives
- `crates/tsm-sensors`: hardware sensors (native, LibreHardwareMonitor, stub)
- `crates/tsm-monitor`: stats rendering and scheduling
- `crates/tsm-ui`: Windows 11 (Fluent) design system on top of gpui-kit
- `apps/tsm-app`: the single `TuringSystemMonitor.exe`, which picks the mode from its arguments
- `apps/tsm-main`: system monitor and tray icon
- `apps/tsm-configure`: settings window
- `apps/tsm-theme-editor`: theme editor
- `installer/`: Inno Setup script and the helper that stops a running monitor during setup
- `scripts/build-installer.ps1`: builds the setup
- `scripts/package.ps1`: packs the portable zip
- `.github/workflows/release.yml`: builds and publishes releases

## License

GPL-3.0-or-later, like the upstream project.
