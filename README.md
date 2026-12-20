# NACODEX

A lightweight, native Windows configuration app for NACODEX tri-mode gaming mice (NJ07 & NJ08 series). Configure button remaps, macros, DPI stages, polling rate, sleep timer, and lighting directly in onboard mouse memory — with no Electron overhead and no background tray process required.

> **Disclaimer:** Unofficial open-source Windows driver utility for NACODEX mice, written in Rust. Provided as-is with no warranty.

## Features

- **Button Remapping** — Interactive mouse diagram with click or drag-and-drop assignment across mouse functions, keyboard keys, system shortcuts, multimedia controls, and macros. Includes per-button default restore and one-click full key reset.
- **Macro Editor & Recorder** — Create, edit, and delete macros with live keyboard, mouse, and modifier-key recording. Choose from **Hold to Loop**, **Toggle (Same Key)**, **Toggle (Any Key)**, or **Play Once** playback modes with customizable or recorded delays.
- **6-Stage DPI Control** — Customize up to 6 color-coded DPI stages with an interactive slider and direct numeric editing, plus instant reset to factory defaults.
- **Performance Tuning** — Adjust polling rate (125 / 250 / 500 / 1000 Hz in 2.4G wireless mode; 1000 Hz fixed when wired), sleep timer (1–100 min or never sleep), scroll direction, and wake-up method (button click or move/click). Includes a live onboard memory summary.
- **Lighting Effects (NJ08 Series)** — Choose onboard lighting effects directly for models with LED control.
- **Multi-Profile Management** — Create, rename, delete, import, and export configuration profiles as JSON, synced straight to the mouse's onboard memory.
- **Device Overview** — View model name, connection mode (Wired / 2.4G), firmware version, max DPI, button count, battery level, and charging status, with a protected factory reset option.
- **Light, Dark & System Themes** — Clean English-only desktop UI with high-contrast Cobalt Blue accents, embedded Roboto typography, crisp scaling, and smooth animations.
- **Lightweight & Tray-Free** — Single fast native Windows app (~9 MB installed) that saves settings straight to the mouse and local storage on close, with no system tray icon left running.

## Supported Mice

| Model | USB Product ID | Keys | Max DPI | Lighting Control |
| :--- | :---: | :---: | :---: | :---: |
| **NJ07** | `0x2157` | 6 | 12,800 | — |
| **NJ08** | `0x2158` | 5 | 12,800 | Yes |
| **NJ07 MC** | `0x2167` | 6 | 24,000 | — |
| **NJ08 MC** | `0x2168` | 5 | 24,000 | Yes |
| **NJ07 MC PRO** | `0x2177` | 6 | 24,000 | — |
| **NJ08 MC PRO** | `0x2178` | 5 | 24,000 | Yes |

Supports both **Wired** (`VID 0xA8A4`) and **2.4G Wireless** (`VID 0xA8A5`) connections.

## Installation

Download **`setup.exe`** from the [Releases](https://github.com/Mashrafi-Zaman/nacodex-mouse-driver/releases/latest) page and run it. The installer sets up Start Menu and optional Desktop shortcuts and handles upgrades and uninstalls cleanly.

## Building from Source (Windows x64)

### Prerequisites

- Rust (`stable-x86_64-pc-windows-gnu` or `msvc`)
- MinGW-w64 (`windres` & `gcc` when targeting `x86_64-pc-windows-gnu`)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (optional, to build `dist/setup.exe`)

### Build & Test

```powershell
cargo test --offline
cargo build --release --target-dir target_v2
```

To package the installer:

```powershell
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer.iss
```

## Project Structure

```text
src/
├── main.rs            # Single instance, quit event listener, window setup
├── assets.rs          # Embedded product images, icons, logos, and Roboto fonts
├── models.rs          # Mouse specifications, data types, and key/button definitions
├── hid_driver.rs      # hidapi discovery, packet encoding, protocol worker, and tests
├── storage.rs         # Local JSON persistence for profiles, macros, and theme mode
├── strings.rs         # English UI strings
└── ui/
    ├── mod.rs         # Root app state, HID event loop, and exit persistence
    ├── theme.rs       # Color palettes, typography, and custom UI controls
    ├── home.rs        # Connected device hub
    ├── detail.rs      # Profile sidebar, header, and tab navigation
    ├── keys_tab.rs    # Button remapper, action browser, and macro editor/recorder
    ├── dpi_tab.rs     # 6-stage DPI cards and slider
    ├── performance_tab.rs # Polling rate, sleep timer, scroll, wake-up, lighting, and summary
    ├── others_tab.rs  # Device information and factory reset
    └── toast.rs       # Status notification overlay
```
