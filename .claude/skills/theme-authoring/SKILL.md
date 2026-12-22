---
name: theme-authoring
description: Rules and tools for creating, porting or fixing display themes in res/themes (theme.yaml + background art), including recreating vendor (TURZX) themes from screenshots, and for packing a theme as a ZIP that the app imports. Use whenever a task adds a new theme, changes a theme.yaml, ports a theme from another app, or the user says a theme looks wrong, crooked or misaligned.
---

# Theme authoring

A theme is one folder with `theme.yaml`, `background.png`, `preview.png` and, when needed, extra images and a `fonts` folder. The app draws the background once, then draws every enabled value on top of it at a fixed position. A theme is done only when its render matches the reference at 2x zoom, element by element.

## A theme is data, never code

This skill is for Turing System Monitor in Rust (`TuringSystemMonitor.exe`), not for the older Python project. The app reads `theme.yaml`, images and fonts, and nothing else.

- Never write a launcher, a patch or a script (`.py`, `.ps1`, `.exe`), and never replace `config.yaml`. The app does not run or read them, so everything they draw is missing on the screen.
- If an effect is not possible with the keys in `theme_example.yaml`, say so and offer the closest supported version. Do not emulate it with code. Animation between values is not supported.
- A progress bar with a texture or a shape (cactus, rope, pipe) is supported: use `BAR_IMAGE`, see **Progress bars**.
- Put every font that is not listed under **Fonts** inside the theme folder, so the theme works on another PC.

## Two kinds of work

| | Own theme (default for a user who wants a skin for themselves or a friend) | Theme bundled with the app |
|---|---|---|
| Where | Any working folder, for example `<Name>/` | `res/themes/<Name>/` in this repository |
| Check | `--check-theme`, see **Check and pack** | `scripts/compare-theme.ps1` and `--check-theme` |
| Result | `<Name>.zip`, added with **Add ZIP** on the Theme page of the settings | A commit |

An own theme needs only the orientation the user has. The rule about variants below is for bundled themes; for an own theme, offer the other orientation and appearance once and make them only if the user agrees.

```
<Name>/
  theme.yaml
  background.png
  preview.png
  bar.png              (only with BAR_IMAGE)
  fonts/<family>/<File>.ttf   (only for fonts the app does not have)
```

`FONT: <family>/<File>.ttf` is looked up in the `fonts` folder of the theme first, then in the fonts of the app.

## Check and pack

Works with the installed app; the repository is not needed. The app is usually in `%LOCALAPPDATA%\Programs\Turing System Monitor`; the schema `theme_example.yaml` is in its `res\themes` folder. In the repository use `target\release\TuringSystemMonitor.exe` or the debug build. The check needs a version later than 0.1.5: an older one ignores the flag and starts the monitor, so ask the user to update first.

1. Check the folder and render the preview:
   ```powershell
   $app = "$env:LOCALAPPDATA\Programs\Turing System Monitor\TuringSystemMonitor.exe"
   & $app --check-theme "<Name>" "<Name>\preview.png" | Out-String
   ```
   The pipe is required: without it PowerShell does not wait and shows nothing.
2. Fix every `ERROR` and `WARNING`: scripts, missing images and fonts, keys the app does not know, elements outside the screen, elements that erase each other. The check is done when it prints `OK`.
3. Open `preview.png` with the Read tool and compare it with the design at 2x, element by element. `OK` means the theme is valid, not that it looks right.
4. Pack the folder itself, so the theme keeps its name, and check the ZIP the same way:
   ```powershell
   Compress-Archive -Path "<Name>" -DestinationPath "<Name>.zip" -Force
   & $app --check-theme "<Name>.zip" | Out-String
   ```
   Several variants can go into one ZIP, each as its own folder.
5. Give the user the ZIP and these steps: open the settings, page **Theme**, **Add ZIP**, choose the file, press **Apply**. The theme appears first in the gallery, under **My themes**. Do not copy own themes into `res/themes`: updates of the app may overwrite them there.

## Files

| File | Purpose |
|---|---|
| `theme.yaml` | Layout. Full schema with every key: `res/themes/theme_example.yaml`. Defaults: `res/themes/default.yaml`. |
| `background.png` | Full-screen art at the exact display size (320x480 portrait or 480x320 landscape for 3.5"). |
| `preview.png` | Render with sample values. The theme picker shows it. Always regenerate it with the compare script. |
| `theme_example.png` | Optional. The reference screenshot when porting a theme from another app. |

Good references: `3.5inchTheme2` (portrait), `LandscapeTechnology` and `LandscapeEarth` (landscape), `tm-landscape` (line graphs, disk read/write).

## Variants of a new theme

- Every new bundled theme (not a port of an existing theme) is made in two orientations: a landscape and a portrait version. Design the portrait layout on its own (320x480 for 3.5"); never rotate or squeeze the landscape one.
- Before starting, ask the user whether they also want the other appearance (dark and light). Offer it every time and let the user decide; make only what they choose.
- Variants of one design share the metadata below, so the settings app shows them as one card with Dark/Light and Landscape/Portrait toggles. Folder names: `<Name> Dark`, `<Name> Light`, `<Name> Dark Portrait`, `<Name> Light Portrait` (orientation also comes from `DISPLAY_ORIENTATION`).

```yaml
collection: modern
family: "<Name>"
appearance: dark
```

Themes without `collection: modern` are listed under Legacy.

## theme.yaml header

```yaml
---
author: "<name>"

display:
  DISPLAY_SIZE: 3.5"
  DISPLAY_ORIENTATION: landscape
  DISPLAY_RGB_LED: 255, 0, 0
```

- `DISPLAY_ORIENTATION` is `portrait` for tall art and `landscape` for wide art. A wrong value rotates the whole theme.
- No comments in `theme.yaml`.
- Keep folder names ASCII. Spaces are allowed. Ports of an existing theme for another size get a suffix, for example `NZXT_C 3.5inch`; never overwrite a theme of another size.

## Workflow

1. Look at the reference (vendor screenshot, mockup or the art itself) at full size. List every element: what it shows, where it is, font, size, color, alignment, unit.
2. Map each element to a stat key (see **Stats**). Write down what has no sensor; those slots stay empty or get a close substitute, and the final report says so.
3. Prepare `background.png`. Never edit vendor files in place; copy them.
4. Write `theme.yaml`.
5. Render and compare:
   ```powershell
   ./scripts/compare-theme.ps1 -Theme "<Name>"
   ```
   It renders the theme with sample values, saves `preview.png`, and writes `target/theme-compare/<Name>.compare.png`: reference on the left, render on the right, both at 2x. Open the comparison with the Read tool. Pass `-Reference <png>` to compare with another image.
6. Go through the comparison one element at a time: position, cap height, font shape, color, alignment, unit, overlap. Fix and render again. Expect four or more passes. "Looks about right" at thumbnail size does not count.
7. Check a portrait theme and a landscape theme in the theme editor too (`TuringSystemMonitor.exe --theme-editor <Name>`) when changing renderer behavior.

The script builds `render_theme` once if it is missing. When several agents work in parallel, build it first in the main session (`cargo build -p tsm-monitor --example render_theme`) so they do not wait on the cargo lock.

## Rendering rules the engine enforces

- **Static images ignore alpha.** They are pasted as opaque rectangles. If the art comes as a background plus a transparent overlay (labels, frames, icons), composite them into one `background.png` beforehand.
- **Every text, bar and graph redraws its own rectangle** from `BACKGROUND_IMAGE` (or fills `BACKGROUND_COLOR`). Always set `BACKGROUND_IMAGE: background.png` so the art shows through. Only use `BACKGROUND_COLOR` when the reference has a solid box there.
- **Overlapping elements erase each other.** A radial redraws the full square around its circle, so static text inside a radial disappears; put such labels into the background art. Keep every text rectangle clear of other elements.
- **Padding.** Values are left-padded with spaces to `MIN_SIZE` (percent defaults to 3, rates to 10). With `ANCHOR: lt` this shifts short numbers to the right. For centered or right-aligned numbers set `MIN_SIZE: 1` and use `ANCHOR: mm` (center) or `rm` / `rt` (right), with X/Y at that anchor point.
- **Units.** `SHOW_UNIT: false` drops `%`, `°C`, `MHz` and so on. Use it whenever the art already bakes the unit, so it is never drawn twice.
- **Network and disk speeds** are printed as `12.3 M/s` by default. Set `RATE_UNIT: M` (or `K` / `G`) on the TEXT block to print a bare number in that unit, for example `80.0`, which matches art with a baked `MB/S`. With `RATE_UNIT` the default `MIN_SIZE` is 5.
- **Fonts** come from the `fonts` folder of the theme or from the app (`res/fonts`, the list below). A font found in neither is replaced with Roboto. Use only fonts whose licence allows sharing, and check that a custom font has every glyph the theme prints: digits, `%`, `°`, `C`, `.`, `:`, `-`, `M`, `G`, and Cyrillic for weather descriptions in Ukrainian. Pick by glyph shape, not habit:
  - 7-segment digits: `digital/DIGITAL-7.TTF` (has no `°`; draw temperatures with `SHOW_UNIT: false` next to a baked `°C`, or use another font for them)
  - rounded sci-fi / gaming: `racespace/RACESPACEREGULAR-Extended.otf`, `geforce/GeForce-Bold.ttf`
  - clean sans: `roboto/Roboto-*.ttf` (Thin to Black)
  - monospace: `jetbrains-mono/*`, `roboto-mono/*`, `generale-mono/*`
  - pixel and CJK: `fusion-pixel/*` (the only font with Chinese glyphs)
  Match the weight too: a thin label in the reference must not become Bold.
- **Font size** is in pixels of the em box, not the cap height. Measure the digit height in the reference and tune FONT_SIZE until the render matches at 2x.
- **Radials**: `X`/`Y` is the center, `RADIUS` the outer edge of the ring, `WIDTH` its thickness inward. Angles are in degrees, 0 at 3 o'clock and growing clockwise (90 is 6 o'clock). When the art already has a painted ring, either place the radial exactly over it (same radius, width, start and end) or leave the ring painted and show only the number. `BAR_COLOR` is the filled part. The unfilled part shows `BACKGROUND_IMAGE` or `BACKGROUND_COLOR`, unless `DRAW_BAR_BACKGROUND: true` paints the whole span in `BAR_BACKGROUND_COLOR` first; use that when the reference ring has a colored remainder (for example orange load over a white rest).
- **Progress bars** (`GRAPH`): set `BAR_OUTLINE: false` unless the reference has an outline. Match thickness exactly; a bar wider than tall fills left to right, a taller one fills bottom to top; `REVERSE_DIRECTION: true` flips that.
- **Bars drawn with an image.** `BAR_IMAGE: bar.png` in a `GRAPH` shows the image instead of a flat color. Draw the full (100 %) bar as a PNG with transparency, exactly `WIDTH` x `HEIGHT`; the app reveals as much of it as the value needs over `BACKGROUND_IMAGE`. `BAR_IMAGE_CAP: 12` keeps the last 12 pixels of the image as the moving tip, so a rounded end stays round at any value. Keep `BAR_COLOR` for older versions. Paint the empty track into the background. Example: `res/themes/Cactus`.
- **Line graphs** only show history in the live app. The single-frame preview shows one point; judge the frame, axis and color only.

## Stats

Available keys, see `theme_example.yaml` for each block's fields:

- `CPU`: PERCENTAGE, FREQUENCY, LOAD (1/5/15 min), TEMPERATURE, FAN_SPEED
- `GPU`: PERCENTAGE, MEMORY_PERCENT, MEMORY_USED, MEMORY_TOTAL, TEMPERATURE, FPS, FAN_SPEED, FREQUENCY
- `MEMORY`: SWAP, VIRTUAL (percent, used, free, total)
- `DISK`: USED, TOTAL, FREE, READ, WRITE (READ and WRITE are live throughput with TEXT and LINE_GRAPH)
- `NET`: ALL, WLO and ETH, each with UPLOAD, UPLOADED, DOWNLOAD, DOWNLOADED. `ALL` is the sum of the Wi-Fi and Ethernet cards chosen in the settings. Use `ALL` for a theme with one network readout; a theme with only `WLO` or only `ETH` shows nothing on a PC that uses the other card.
- `DATE` (day and hour with formats), `UPTIME`, `WEATHER` (temperature, felt, humidity, description, update time), `PING`, `CUSTOM`

Not available, so the slot stays empty or gets a stated substitute: volume, disk temperature, per-core clocks or loads, CPU or GPU model name as live text, power in watts, voltage, music player.

Each stat block has its own `INTERVAL` in seconds. Use 1 to 2 for CPU, GPU and network, 5 to 10 for disk usage, 60 or more for weather.

## Sample values in previews

Previews use fixed sample values: 50 % for every load, 67.3 °C, 2.40 GHz CPU, 1.50 GHz GPU, 64 GB RAM, 1000 GB disk, 120.5 MB/s for every network and disk rate (the top of a gigabit link), date 2023/9/6 17:36. These are near the widest common values. Fast NVMe disks can reach four digits (`3012.5`), so give disk rate text one extra character of room. Every text box must fit them without clipping or touching a neighbor.

## Porting vendor themes (TURZX and others)

- Vendor art for the 3.5" screen lives in the Python project's `res/themes/--Theme examples/3.5inch/`: `<Name>_theme_background.png` plus `<Name>_theme_example.png`, or a folder of `theme_res_*.png` layers without an example.
- Set `author: "TURZX"` (or the real vendor) and copy the example to `theme_example.png` so later fixes can compare against it.
- Recreate the example as it is: same positions, fonts, sizes and colors. Do not redesign.
- Labels baked into the art stay. Text you draw yourself is English unless you use `fusion-pixel`.
- Before making a theme from a folder of layers, check whether it is the same art as an example theme (same picture, maybe a different crop); skip true duplicates.

## Done checklist

- [ ] The theme folder has only `theme.yaml`, images and fonts: no scripts, no `config.yaml`.
- [ ] `--check-theme` prints `OK` for the folder, and for the ZIP when the user gets one.
- [ ] An own theme was delivered as a ZIP together with the steps to add it.
- [ ] Comparison at 2x shows every element in the same place as the reference, with the same font shape, size, color and alignment.
- [ ] No text is clipped, overlaps baked labels, or draws a unit the art already has.
- [ ] Sample values fit (120.5 rates, 5-digit memory values).
- [ ] `preview.png` was regenerated by the compare script or `--check-theme` after the last change.
- [ ] A new bundled theme has both a landscape and a portrait version, plus the other appearance if the user asked for it, all with the same `family` metadata.
- [ ] Orientation and `DISPLAY_SIZE` are right; the theme appears in the settings picker for that screen.
- [ ] Missing sensors are listed in the report or commit message.
- [ ] No files outside the theme folder changed, except a composited `background.png` that is a copy, never a vendor original.
