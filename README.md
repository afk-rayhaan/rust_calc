# rust_calc

A customizable desktop calculator built in Rust (`eframe`/`egui`) with an embedded window icon (`winres` + `icon.ico`), switchable modes, live expression/result readout, and retro typography and color themes.

## Features

- **Modes:** Switch between **Simple** and **Sci** in the top bar.
- **Display & Utilities:** Live expression preview with `= result` output, **Hist** (history), and **Copy** (clipboard).
- **Typography Styles:** **IBM Term**, **DotMatrix**, and **Kounter**.
- **Color Themes:** **Espresso**, **Matrix**, **Nord**, and **Cyber**.

## Download (Windows)

1. Grab the latest release from [Releases](https://github.com/afk-rayhaan/rust_calc/releases) (`rust_calc-windows-x86_64.zip`).
2. Extract and run `rust_calc.exe`.
3. If Windows SmartScreen warns about an unsigned binary, select **More info → Run anyway**.

## Build from Source

```bash
git clone [https://github.com/afk-rayhaan/rust_calc.git](https://github.com/afk-rayhaan/rust_calc.git)
cd rust_calc
cargo build --release
