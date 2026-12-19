# NACODEX 2.0 (Rust Remake)

A lightweight, native Windows mouse configuration utility for NACODEX tri-mode gaming mice, reverse-engineered and rewritten in pure Rust (`egui` / `eframe` + `hidapi`) with an English-only Material Design 3 Expressive UI.

> **Disclaimer:** Unofficial open-source clean-room Rust implementation built from protocol analysis of NACODEX 2.0. Provided as-is with no warranty.

## Supported Mice

| Model | USB Product ID | Keys | Max DPI | Lighting Control |
| :--- | :---: | :---: | :---: | :---: |
| **NJ07** | `0x2157` (`8535`) | 6 | 12,800 | — |
| **NJ08** | `0x2158` (`8536`) | 5 | 12,800 | Yes |
| **NJ07 MC** | `0x2167` (`8551`) | 6 | 24,000 | — |
| **NJ08 MC** | `0x2168` (`8552`) | 5 | 24,000 | Yes |
| **NJ07 MC PRO** | `0x2177` (`8567`) | 6 | 24,000 | — |
| **NJ08 MC PRO** | `0x2178` (`8568`) | 5 | 24,000 | Yes |

- **HID Vendor IDs:** Wired `0xA8A4` (`43172`), 2.4G Wireless `0xA8A5` (`43173`), Usage Page `0xFF01`, Usage `0x0010`.

## Features

- **Native Rust Performance:** Single ~9.4 MB standalone executable with no Electron/Chromium runtime overhead.
- **English-Only Material 3 Expressive UI:** Light, Dark, and System theme modes with Cobalt Blue accents, embedded Roboto fonts, high-res NACODEXˣ branding, crisp multi-size app icon, lightweight animations, and high-DPI scaling.
- **Device & Profile Management:** Multiple local profiles (create, rename, delete, import/export JSON) synced directly to device memory.
- **Key Remapping & Macro Editor:** 50/50 split button editor with interactive mouse diagram, drag-and-drop and click assignment, live keyboard/mouse macro recorder (including modifier keys and customizable standard delays), and per-key/full reset.
- **DPI Stages:** 6 color-coded DPI stages with an interactive chunky slider aligned to tick marks and direct numeric editing.
- **Performance & Device Info:** Sleep timer, scroll direction, polling rate (125/250/500/1000 Hz in 2.4G mode), wake-up mode, lighting modes (NJ08 series), onboard memory summary tiles, firmware version display, and factory reset.
- **Clean Exit & Persistent Settings:** Closes cleanly without sitting in the system tray; flushes pending HID writes to the mouse's onboard memory and saves local profiles/macros before exiting, with `--quit` support for seamless upgrades via `setup.exe`.

## Installation

Download the latest release from the [Releases](https://github.com/Mashrafi-Zaman/nacodex-mouse-driver/releases) page:

- **`setup.exe`** — Windows x64 Inno Setup installer (creates Start Menu / optional Desktop shortcuts and automatically stops running instances during upgrades).
- **`nacodex.exe`** — Portable standalone Windows x64 binary.

## Building from Source (Windows x64)

### Prerequisites

- Rust (`stable-x86_64-pc-windows-gnu` or `msvc`)
- MinGW-w64 (`windres` & `gcc` when targeting `x86_64-pc-windows-gnu`)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (optional, for building `dist/setup.exe`)

### Build & Test

```powershell
cargo test --offline
cargo build --release --target-dir target_v2
```

To package the Windows installer (`dist/setup.exe`):

```powershell
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer.iss
```

## Project Structure

```text
src/
├── main.rs            # Single instance, Win32 quit listener, window setup
├── assets.rs          # Embedded mouse PNGs, SVG icons, ICO resource, Roboto fonts
├── models.rs          # Supported mouse specs, HID data structures, button/key mappings
├── hid_driver.rs      # hidapi device discovery, packet encoding, protocol worker + tests
├── storage.rs         # Per-model JSON persistence for profiles and macros
├── strings.rs         # English UI strings
└── ui/
    ├── mod.rs         # Root app state, HID event loop, state save & exit flush
    ├── theme.rs       # Material 3 Expressive colors, typography, and custom widgets
    ├── home.rs        # Connected device hub
    ├── detail.rs      # Profile sidebar, navigation bar, and tab container
    ├── keys_tab.rs    # Interactive button remapper, action browser, macro wizard/editor
    ├── dpi_tab.rs     # 6-stage DPI cards and slider
    ├── performance_tab.rs # Sleep, scroll, polling rate, lighting, wake-up settings
    ├── others_tab.rs  # Device info and factory reset
    └── toast.rs       # Toast notification overlay
```
