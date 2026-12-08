# Turing System Monitor (Rust)

Rust rewrite of [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python).

This is a private, independent fork. It is not meant to be merged back into the upstream Python repository.

The `res/` folder (themes, fonts, icons) and `config.yaml` keep the same format as the Python version.

## Layout

- `crates/tsm-core` — paths, `config.yaml`, themes (merged with `res/themes/default.yaml`), colors, logging
- `crates/tsm-lcd` — `LcdComm` drivers for each display revision and the drawing primitives
- `crates/tsm-sensors` — hardware sensors
- `crates/tsm-monitor` — stats rendering and scheduling
- `crates/tsm-ui` — Windows 11 (Fluent) design system on top of gpui-kit
- `apps/tsm-main` — system monitor (`main`)
- `apps/tsm-configure` — configuration window (`configure`)
