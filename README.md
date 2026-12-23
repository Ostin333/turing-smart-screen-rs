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

For scripts: `TuringSystemMonitor.exe` alone runs the monitor (or opens the settings if it already runs), `--settings` opens the settings and `--theme-editor [theme]` opens the theme editor. `--check-theme <folder or ZIP>` checks a theme.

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

| Design | Dark | Light |
|---|---|---|
| **Fluent**<br>Windows 11: Mica cards with Task Manager style graphs | <img src="res/themes/Minimal%20Fluent%20Dark/preview.png" width="300" alt="Fluent, dark"> | <img src="res/themes/Minimal%20Fluent%20Light/preview.png" width="300" alt="Fluent, light"> |
| **Glass**<br>macOS: frosted widgets over a colorful wallpaper, load rings | <img src="res/themes/Minimal%20Glass%20Dark/preview.png" width="300" alt="Glass, dark"> | <img src="res/themes/Minimal%20Glass%20Light/preview.png" width="300" alt="Glass, light"> |
| **Mono**<br>Monospace rows with one accent color and history graphs | <img src="res/themes/Minimal%20Mono%20Dark/preview.png" width="300" alt="Mono, dark"> | <img src="res/themes/Minimal%20Mono%20Light/preview.png" width="300" alt="Mono, light"> |
| **Paper**<br>Soft cards with progress bars and sparklines | <img src="res/themes/Minimal%20Paper%20Dark/preview.png" width="300" alt="Paper, dark"> | <img src="res/themes/Minimal%20Paper%20Light/preview.png" width="300" alt="Paper, light"> |
| **Aurora**<br>Large typography over a northern-lights gradient | <img src="res/themes/Minimal%20Aurora%20Dark/preview.png" width="300" alt="Aurora, dark"> | <img src="res/themes/Minimal%20Aurora%20Light/preview.png" width="300" alt="Aurora, light"> |
| **Bento**<br>Bento grid with a large CPU graph and small rings | <img src="res/themes/Minimal%20Bento%20Dark/preview.png" width="300" alt="Bento, dark"> | <img src="res/themes/Minimal%20Bento%20Light/preview.png" width="300" alt="Bento, light"> |
| **Gauge**<br>Half-circle speedometers | <img src="res/themes/Minimal%20Gauge%20Dark/preview.png" width="300" alt="Gauge, dark"> | <img src="res/themes/Minimal%20Gauge%20Light/preview.png" width="300" alt="Gauge, light"> |
| **Retro**<br>Amber terminal with a pixel font and scanlines | <img src="res/themes/Minimal%20Retro%20Dark/preview.png" width="300" alt="Retro, dark"> | <img src="res/themes/Minimal%20Retro%20Light/preview.png" width="300" alt="Retro, light"> |
| **Neon**<br>Glowing outlines with a graph in every card | <img src="res/themes/Minimal%20Neon%20Dark/preview.png" width="300" alt="Neon, dark"> | <img src="res/themes/Minimal%20Neon%20Light/preview.png" width="300" alt="Neon, light"> |
| **Material**<br>Material You tonal cards with 270° gauges | <img src="res/themes/Minimal%20Material%20Dark/preview.png" width="300" alt="Material, dark"> | <img src="res/themes/Minimal%20Material%20Light/preview.png" width="300" alt="Material, light"> |
| **Equalizer**<br>Tall vertical bars | <img src="res/themes/Minimal%20Equalizer%20Dark/preview.png" width="300" alt="Equalizer, dark"> | <img src="res/themes/Minimal%20Equalizer%20Light/preview.png" width="300" alt="Equalizer, light"> |
| **Blueprint**<br>Technical drawing with a grid and a table | <img src="res/themes/Minimal%20Blueprint%20Dark/preview.png" width="300" alt="Blueprint, dark"> | <img src="res/themes/Minimal%20Blueprint%20Light/preview.png" width="300" alt="Blueprint, light"> |
| **E-Ink**<br>High-contrast monochrome with wide bars | <img src="res/themes/Minimal%20E-Ink%20Dark/preview.png" width="300" alt="E-Ink, dark"> | <img src="res/themes/Minimal%20E-Ink%20Light/preview.png" width="300" alt="E-Ink, light"> |
| **Sage**<br>Dotted rings in muted green | <img src="res/themes/Minimal%20Sage%20Dark/preview.png" width="300" alt="Sage, dark"> | <img src="res/themes/Minimal%20Sage%20Light/preview.png" width="300" alt="Sage, light"> |
| **Sunset**<br>Warm gradient with large thin numbers | <img src="res/themes/Minimal%20Sunset%20Dark/preview.png" width="300" alt="Sunset, dark"> | <img src="res/themes/Minimal%20Sunset%20Light/preview.png" width="300" alt="Sunset, light"> |
| **tm-landscape**<br>Outlined line graphs for every value | <img src="res/themes/tm-landscape/preview.png" width="300" alt="tm-landscape, dark"> | <img src="res/themes/tm-landscape%20Light/preview.png" width="300" alt="tm-landscape, light"> |
| **Swiss**<br>Swiss typographic grid with huge numbers and a red accent | <img src="res/themes/Minimal%20Swiss%20Dark/preview.png" width="300" alt="Swiss, dark"> | <img src="res/themes/Minimal%20Swiss%20Light/preview.png" width="300" alt="Swiss, light"> |
| **Cockpit**<br>Aircraft instrument panel with vertical tape gauges | <img src="res/themes/Minimal%20Cockpit%20Dark/preview.png" width="300" alt="Cockpit, dark"> | <img src="res/themes/Minimal%20Cockpit%20Light/preview.png" width="300" alt="Cockpit, light"> |
| **Holo**<br>Sci-fi HUD with segmented dials and cut-corner frames | <img src="res/themes/Minimal%20Holo%20Dark/preview.png" width="300" alt="Holo, dark"> | <img src="res/themes/Minimal%20Holo%20Light/preview.png" width="300" alt="Holo, light"> |
| **Pastel**<br>Candy-colored pill tiles | <img src="res/themes/Minimal%20Pastel%20Dark/preview.png" width="300" alt="Pastel, dark"> | <img src="res/themes/Minimal%20Pastel%20Light/preview.png" width="300" alt="Pastel, light"> |
| **Carbon**<br>Racing telemetry on carbon fibre or brushed aluminium | <img src="res/themes/Minimal%20Carbon%20Dark/preview.png" width="300" alt="Carbon, dark"> | <img src="res/themes/Minimal%20Carbon%20Light/preview.png" width="300" alt="Carbon, light"> |
| **Orbit**<br>CPU as a sun, GPU and memory as planets on their orbits | <img src="res/themes/Minimal%20Orbit%20Dark/preview.png" width="300" alt="Orbit, dark"> | <img src="res/themes/Minimal%20Orbit%20Light/preview.png" width="300" alt="Orbit, light"> |
| **Circuit**<br>Circuit board with chips, traces and connectors | <img src="res/themes/Minimal%20Circuit%20Dark/preview.png" width="300" alt="Circuit, dark"> | <img src="res/themes/Minimal%20Circuit%20Light/preview.png" width="300" alt="Circuit, light"> |
| **Brutal**<br>Neo-brutalism: flat bright cards, thick borders, hard shadows | <img src="res/themes/Minimal%20Brutal%20Dark/preview.png" width="300" alt="Brutal, dark"> | <img src="res/themes/Minimal%20Brutal%20Light/preview.png" width="300" alt="Brutal, light"> |
| **Stripe**<br>Dense list of thin full-width bars | <img src="res/themes/Minimal%20Stripe%20Dark/preview.png" width="300" alt="Stripe, dark"> | <img src="res/themes/Minimal%20Stripe%20Light/preview.png" width="300" alt="Stripe, light"> |
| **Zen**<br>Japandi: an ink-brush circle and lots of empty space | <img src="res/themes/Minimal%20Zen%20Dark/preview.png" width="300" alt="Zen, dark"> | <img src="res/themes/Minimal%20Zen%20Light/preview.png" width="300" alt="Zen, light"> |
| **Terminal**<br>Code editor with syntax-colored values and a status bar | <img src="res/themes/Minimal%20Terminal%20Dark/preview.png" width="300" alt="Terminal, dark"> | <img src="res/themes/Minimal%20Terminal%20Light/preview.png" width="300" alt="Terminal, light"> |
| **Flipboard**<br>Split-flap departure board with a clock | <img src="res/themes/Minimal%20Flipboard%20Dark/preview.png" width="300" alt="Flipboard, dark"> | <img src="res/themes/Minimal%20Flipboard%20Light/preview.png" width="300" alt="Flipboard, light"> |
| **Scope**<br>Oscilloscope with live traces for CPU, GPU and memory | <img src="res/themes/Minimal%20Scope%20Dark/preview.png" width="300" alt="Scope, dark"> | <img src="res/themes/Minimal%20Scope%20Light/preview.png" width="300" alt="Scope, light"> |
| **Nixie**<br>Glowing glass tubes on wood or ivory | <img src="res/themes/Minimal%20Nixie%20Dark/preview.png" width="300" alt="Nixie, dark"> | <img src="res/themes/Minimal%20Nixie%20Light/preview.png" width="300" alt="Nixie, light"> |
| **Cassette**<br>Cassette tape with the reels as CPU and GPU gauges | <img src="res/themes/Minimal%20Cassette%20Dark/preview.png" width="300" alt="Cassette, dark"> | <img src="res/themes/Minimal%20Cassette%20Light/preview.png" width="300" alt="Cassette, light"> |
| **Vinyl**<br>Turntable with the CPU load in the grooves | <img src="res/themes/Minimal%20Vinyl%20Dark/preview.png" width="300" alt="Vinyl, dark"> | <img src="res/themes/Minimal%20Vinyl%20Light/preview.png" width="300" alt="Vinyl, light"> |
| **Ocean**<br>Section through the sea with load bars hanging from buoys | <img src="res/themes/Minimal%20Ocean%20Dark/preview.png" width="300" alt="Ocean, dark"> | <img src="res/themes/Minimal%20Ocean%20Light/preview.png" width="300" alt="Ocean, light"> |
| **Forest**<br>Misty pine layers at night or in morning fog | <img src="res/themes/Minimal%20Forest%20Dark/preview.png" width="300" alt="Forest, dark"> | <img src="res/themes/Minimal%20Forest%20Light/preview.png" width="300" alt="Forest, light"> |
| **Topo**<br>Contour map with a legend | <img src="res/themes/Minimal%20Topo%20Dark/preview.png" width="300" alt="Topo, dark"> | <img src="res/themes/Minimal%20Topo%20Light/preview.png" width="300" alt="Topo, light"> |
| **Sakura**<br>Blossoming branch, large clock and empty space | <img src="res/themes/Minimal%20Sakura%20Dark/preview.png" width="300" alt="Sakura, dark"> | <img src="res/themes/Minimal%20Sakura%20Light/preview.png" width="300" alt="Sakura, light"> |
| **Glacier**<br>Low-poly ice split into shards | <img src="res/themes/Minimal%20Glacier%20Dark/preview.png" width="300" alt="Glacier, dark"> | <img src="res/themes/Minimal%20Glacier%20Light/preview.png" width="300" alt="Glacier, light"> |
| **Bauhaus**<br>Geometric poster in primary colors | <img src="res/themes/Minimal%20Bauhaus%20Dark/preview.png" width="300" alt="Bauhaus, dark"> | <img src="res/themes/Minimal%20Bauhaus%20Light/preview.png" width="300" alt="Bauhaus, light"> |
| **Memphis**<br>Playful 80s shapes, squiggles and confetti | <img src="res/themes/Minimal%20Memphis%20Dark/preview.png" width="300" alt="Memphis, dark"> | <img src="res/themes/Minimal%20Memphis%20Light/preview.png" width="300" alt="Memphis, light"> |
| **Comic**<br>Comic panels with halftone dots and speech bubbles | <img src="res/themes/Minimal%20Comic%20Dark/preview.png" width="300" alt="Comic, dark"> | <img src="res/themes/Minimal%20Comic%20Light/preview.png" width="300" alt="Comic, light"> |
| **Origami**<br>Folded paper sheets and a paper plane | <img src="res/themes/Minimal%20Origami%20Dark/preview.png" width="300" alt="Origami, dark"> | <img src="res/themes/Minimal%20Origami%20Light/preview.png" width="300" alt="Origami, light"> |
| **Deco**<br>Art deco gold fans and stepped frames | <img src="res/themes/Minimal%20Deco%20Dark/preview.png" width="300" alt="Deco, dark"> | <img src="res/themes/Minimal%20Deco%20Light/preview.png" width="300" alt="Deco, light"> |
| **Neumorph**<br>Soft raised and pressed surfaces with one accent | <img src="res/themes/Minimal%20Neumorph%20Dark/preview.png" width="300" alt="Neumorph, dark"> | <img src="res/themes/Minimal%20Neumorph%20Light/preview.png" width="300" alt="Neumorph, light"> |
| **Clay**<br>Puffy candy-colored shapes | <img src="res/themes/Minimal%20Clay%20Dark/preview.png" width="300" alt="Clay, dark"> | <img src="res/themes/Minimal%20Clay%20Light/preview.png" width="300" alt="Clay, light"> |
| **Boarding**<br>Boarding pass with a barcode and a tear-off stub | <img src="res/themes/Minimal%20Boarding%20Dark/preview.png" width="300" alt="Boarding, dark"> | <img src="res/themes/Minimal%20Boarding%20Light/preview.png" width="300" alt="Boarding, light"> |
| **Receipt**<br>Thermal paper receipt with dotted leaders | <img src="res/themes/Minimal%20Receipt%20Dark/preview.png" width="300" alt="Receipt, dark"> | <img src="res/themes/Minimal%20Receipt%20Light/preview.png" width="300" alt="Receipt, light"> |
| **Tiles**<br>Mosaic of solid color tiles with heavy type | <img src="res/themes/Minimal%20Tiles%20Dark/preview.png" width="300" alt="Tiles, dark"> | <img src="res/themes/Minimal%20Tiles%20Light/preview.png" width="300" alt="Tiles, light"> |
| **Rings**<br>Concentric load arcs around a clock | <img src="res/themes/Minimal%20Rings%20Dark/preview.png" width="300" alt="Rings, dark"> | <img src="res/themes/Minimal%20Rings%20Light/preview.png" width="300" alt="Rings, light"> |
| **Lunar**<br>Large cratered moon with a thin clock | <img src="res/themes/Minimal%20Lunar%20Dark/preview.png" width="300" alt="Lunar, dark"> | <img src="res/themes/Minimal%20Lunar%20Light/preview.png" width="300" alt="Lunar, light"> |
| **Constellation**<br>Antique star atlas with stats as named stars | <img src="res/themes/Minimal%20Constellation%20Dark/preview.png" width="300" alt="Constellation, dark"> | <img src="res/themes/Minimal%20Constellation%20Light/preview.png" width="300" alt="Constellation, light"> |
| **Radar**<br>Radar scope with target labels | <img src="res/themes/Minimal%20Radar%20Dark/preview.png" width="300" alt="Radar, dark"> | <img src="res/themes/Minimal%20Radar%20Light/preview.png" width="300" alt="Radar, light"> |
| **Subway**<br>Transit map where the lines are load bars | <img src="res/themes/Minimal%20Subway%20Dark/preview.png" width="300" alt="Subway, dark"> | <img src="res/themes/Minimal%20Subway%20Light/preview.png" width="300" alt="Subway, light"> |
| **Chalk**<br>Chalkboard, or a whiteboard in the light version | <img src="res/themes/Minimal%20Chalk%20Dark/preview.png" width="300" alt="Chalk, dark"> | <img src="res/themes/Minimal%20Chalk%20Light/preview.png" width="300" alt="Chalk, light"> |
| **Mosaic**<br>Stained glass around clear panes | <img src="res/themes/Minimal%20Mosaic%20Dark/preview.png" width="300" alt="Mosaic, dark"> | <img src="res/themes/Minimal%20Mosaic%20Light/preview.png" width="300" alt="Mosaic, light"> |

Eight more add the weather, a clock and the date:

| Design | Dark | Light |
|---|---|---|
| **Skyline**<br>City skyline under a day or night sky | <img src="res/themes/Minimal%20Skyline%20Dark/preview.png" width="300" alt="Skyline, dark"> | <img src="res/themes/Minimal%20Skyline%20Light/preview.png" width="300" alt="Skyline, light"> |
| **Forecast**<br>Weather app: a large temperature card and stat cards | <img src="res/themes/Minimal%20Forecast%20Dark/preview.png" width="300" alt="Forecast, dark"> | <img src="res/themes/Minimal%20Forecast%20Light/preview.png" width="300" alt="Forecast, light"> |
| **Horizon**<br>Sun on the horizon with a huge thin clock | <img src="res/themes/Minimal%20Horizon%20Dark/preview.png" width="300" alt="Horizon, dark"> | <img src="res/themes/Minimal%20Horizon%20Light/preview.png" width="300" alt="Horizon, light"> |
| **Widget**<br>Phone home screen widgets with ring gauges | <img src="res/themes/Minimal%20Widget%20Dark/preview.png" width="300" alt="Widget, dark"> | <img src="res/themes/Minimal%20Widget%20Light/preview.png" width="300" alt="Widget, light"> |
| **Almanac**<br>Desk calendar page with a ledger and weather notes | <img src="res/themes/Minimal%20Almanac%20Dark/preview.png" width="300" alt="Almanac, dark"> | <img src="res/themes/Minimal%20Almanac%20Light/preview.png" width="300" alt="Almanac, light"> |
| **Dunes**<br>Flat desert dunes with the clock inside a giant sun or moon | <img src="res/themes/Minimal%20Dunes%20Dark/preview.png" width="300" alt="Dunes, dark"> | <img src="res/themes/Minimal%20Dunes%20Light/preview.png" width="300" alt="Dunes, light"> |
| **Gazette**<br>Newspaper front page with a weather box | <img src="res/themes/Minimal%20Gazette%20Dark/preview.png" width="300" alt="Gazette, dark"> | <img src="res/themes/Minimal%20Gazette%20Light/preview.png" width="300" alt="Gazette, light"> |
| **Hardware**<br>Drawn CPU, graphics card and memory icons with load bars | <img src="res/themes/Minimal%20Hardware%20Dark/preview.png" width="300" alt="Hardware, dark"> | <img src="res/themes/Minimal%20Hardware%20Light/preview.png" width="300" alt="Hardware, light"> |

Three designs are built from toy bricks, with brick progress bars, a clock and weather. They are fan art, not affiliated with or endorsed by the LEGO Group or Warner Bros.:

| Design | Landscape | Portrait |
|---|---|---|
| **Hogwarts Night**<br>Castle with lit windows on a cliff, a broom rider in front of the moon | <img src="res/themes/Hogwarts%20Night%20Dark/preview.png" width="300" alt="Hogwarts Night Dark"> | <img src="res/themes/Hogwarts%20Night%20Dark%20Portrait/preview.png" width="160" alt="Hogwarts Night Dark Portrait"> |
| **Hogwarts Great Hall**<br>Floating candles, values on the four house banners | <img src="res/themes/Hogwarts%20Great%20Hall%20Dark/preview.png" width="300" alt="Hogwarts Great Hall Dark"> | <img src="res/themes/Hogwarts%20Great%20Hall%20Dark%20Portrait/preview.png" width="160" alt="Hogwarts Great Hall Dark Portrait"> |
| **Hogwarts Express**<br>Steam train on a viaduct, values on the carriages | <img src="res/themes/Hogwarts%20Express%20Light/preview.png" width="300" alt="Hogwarts Express Light"> | <img src="res/themes/Hogwarts%20Express%20Light%20Portrait/preview.png" width="160" alt="Hogwarts Express Light Portrait"> |

**Cactus** is a portrait theme made by a user, with cacti as progress bars, weather and Ukrainian labels:

<img src="res/themes/Cactus/preview.png" width="240" alt="Cactus">

The modern designs above for a screen mounted vertically:

<details>
<summary>Portrait, dark</summary>

![All modern designs, portrait, dark](docs/screenshots/themes-portrait-dark.webp)

</details>

<details>
<summary>Portrait, light</summary>

![All modern designs, portrait, light](docs/screenshots/themes-portrait-light.webp)

</details>

Every one shows CPU, GPU and memory load with temperature; most also show network upload/download and disk read/write (calm designs such as Zen, Sakura and Lunar keep only the essentials). The weather themes need a free OpenWeatherMap API key, entered on the Weather & ping page of the settings, where you can also find your city by name; without a key they show "No weather API key" in place of the weather. The upstream themes and the TURZX themes stay available under Legacy.

### Making your own theme

The easiest way to add a theme is a ZIP: open the settings, go to **Theme**, press **Add ZIP** (or **Add folder**) and choose the file. The theme appears first in the gallery, under **My themes**. Own themes are kept in the `my-themes` folder next to the app, so updates do not touch them.

A theme is one folder with `theme.yaml`, images and, if needed, its own fonts in a `fonts` subfolder. Scripts are not run. To start from an existing theme, copy its folder from `res/themes` to `my-themes`, give it a new name, edit its `theme.yaml` and `background.png`, and watch the result live in the theme editor. Keys are described in `res/themes/theme_example.yaml`.

Progress bars can be drawn with an image: set `BAR_IMAGE` (and `BAR_IMAGE_CAP` for the tip) in a `GRAPH` block, as the `Cactus` theme does.

Before sharing a theme, check it. The command lists missing files, unknown keys and overlapping elements, and renders a preview:

```powershell
.\TuringSystemMonitor.exe --check-theme "My theme" preview.png | Out-String
```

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
