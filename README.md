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
git clone https://github.com/afk-rayhaan/rust_calc.git
cd rust_calc
cargo build --release
```
## Screenshots

<details>
<summary>Click to view screenshots</summary>

| Espresso (IBM Term) | Espresso (DotMatrix) | Matrix (IBM Term) |
| :---: | :---: | :---: |
| <img width="260" alt="Screenshot 2026-12-29 01-10-00" src="https://github.com/user-attachments/assets/ac5df34e-2988-4fc7-a491-764a9cb94710" /> | <img width="260" alt="Screenshot 2026-12-29 01-11-08" src="https://github.com/user-attachments/assets/45824cbb-ad2f-4fcb-b67f-102eeea6926f" /> | <img width="260" alt="Screenshot 2026-12-29 01-11-02" src="https://github.com/user-attachments/assets/61234ee4-36f3-4e87-bc48-b12af3346a7f" /> |

| Nord (DotMatrix) | Cyber (Kounter) |
| :---: | :---: |
| <img width="260" alt="Screenshot 2026-12-29 01-10-46" src="https://github.com/user-attachments/assets/8eadfc24-7029-4626-aea8-6c6952654c69" /> | <img width="260" alt="Screenshot 2026-12-29 01-10-16" src="https://github.com/user-attachments/assets/39d90f18-99fc-44b2-b6d2-df9c737a555e" /> |

</details>

## License & Credits

- **License:** MIT License (see `LICENSE`).
- **Author:** `afk-rayhaan` (Rayhaan Khan).
- **AI Assistance:** Built with the help of Gemini.
