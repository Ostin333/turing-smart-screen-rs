# Turing System Monitor (Rust)

A Rust rewrite of [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python). It shows CPU, GPU, memory, network and disk activity on small USB-C screens (Turing, XuanFang, Kipye, WeAct).

This is a private, independent fork. It will not be merged back into the upstream Python repository.

The `res/` folder (themes, fonts, icons) and `config.yaml` use the same format as the Python version. All upstream themes work without changes. The upstream theme example images and unused CJK and emoji fonts are left out to keep the repository small.

![tm-landscape theme on a 3.5" screen](docs/screenshots/display-tm-landscape.png)

*The `tm-landscape` theme with live data. It uses a pure black background to limit burn-in, and shows disk read and write speeds in real time.*

## Apps

| App | What it does |
| --- | --- |
| `main.exe` | The system monitor. It runs in the background, shows a tray icon and draws the theme on the screen. |
| `configure.exe` | Settings window: screen model, theme, sensors, weather, ping and startup. |
| `theme-editor.exe` | Live preview of a theme. It reloads each time `theme.yaml` is saved. |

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

## Download

Ready-to-run builds for Windows are on the [Releases](https://github.com/Ostin333/turing-smart-screen-rs/releases) page.

1. Download `TuringSystemMonitor-<version>-windows-x64.zip` and unpack it to a folder of your choice.
2. Run `configure.exe`, pick your screen model and theme, then press **Save and run**.
3. To start it with Windows, turn on **Start automatically when I sign in** on the Startup page.

CPU temperature needs administrator rights and the [PawnIO](https://pawnio.eu/) driver. Without them the monitor still runs and shows everything else.

## Build

Install [Rust](https://rustup.rs/) and the Visual Studio Build Tools with the C++ workload, then:

```powershell
cargo build --release
cargo test --workspace
```

The executables are in `target/release`. To get the same zip as a release:

```powershell
./scripts/package.ps1 -Version v0.1.0
```

The zip is written to `dist/`.

## Publishing a release

Push a version tag. GitHub Actions then tests, builds and packages the app, and attaches the zip to a new release:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

The same workflow can be started by hand from the Actions tab. That run stores the zip as a build artifact and does not create a release.

## Layout

- `crates/tsm-core`: paths, `config.yaml`, themes (merged with `res/themes/default.yaml`), colors, logging
- `crates/tsm-lcd`: `LcdComm` drivers for each display revision, and the drawing primitives
- `crates/tsm-sensors`: hardware sensors (native, LibreHardwareMonitor, stub)
- `crates/tsm-monitor`: stats rendering and scheduling
- `crates/tsm-ui`: Windows 11 (Fluent) design system on top of gpui-kit
- `apps/tsm-main`: system monitor (`main`)
- `apps/tsm-configure`: settings window (`configure`)
- `apps/tsm-theme-editor`: theme editor (`theme-editor`)
- `scripts/package.ps1`: packs the release zip
- `.github/workflows/release.yml`: builds and publishes releases

## License

GPL-3.0-or-later, like the upstream project.
