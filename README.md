<div align="center">
  <img src="src-tauri/icons/icon.png" width="88" alt="Focus app icon" />
  <h1>Focus</h1>
  <p><strong>A customizable Pomodoro timer for Windows.</strong></p>
  <p><a href="https://infinityx5964.github.io/PomodoroTimer/">Visit the website ↗</a></p>
  <p>Stay in the flow with a beautifully minimal timer, thoughtful break tools, detailed progress tracking, and a floating always-on-top mode.</p>
  <p>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?style=flat-square&logo=windows" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/license-Unlicensed-lightgrey?style=flat-square" alt="No license specified" />
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/focus-main.webp" width="440" alt="Focus Pomodoro timer showing the focus session, circular progress ring, playback controls, and task list" />
</p>

## Website

The product website lives in [`docs/`](docs/) and is deployed automatically with GitHub Pages whenever the `docs/` directory changes on `main`. After enabling GitHub Pages with **GitHub Actions** as the build and deployment source in the repository settings, it will be available at:

**https://infinityx5964.github.io/PomodoroTimer/**

The site includes a responsive product landing page, feature showcase, application screenshots, an interactive browser timer demo, download and source links, social preview metadata, and the project favicon/logo. The supplied Focus icon is also used for the desktop application icons.

## Overview

Focus is a desktop Pomodoro timer built with a custom HTML, CSS, and JavaScript interface, packaged as a native Windows application using Tauri 2 and Rust. Its dark glass interface is designed to stay out of the way while giving you control over how you work and take breaks.

## Features

### Focus timer
- Focus, short-break, and long-break sessions.
- Configurable session lengths and long-break intervals.
- Optional automatic session progression.
- Overtime prompt when a focus session ends.
- Circular timer, progress indicator, and session-cycle markers.

### Tasks and productivity
- Add, complete, delete, and select focus tasks.
- Keep task and session data between launches.
- Track completed focus sessions and time spent per task.
- Log distractions during active focus sessions.

### Progress and history
- Daily focus-session goal and completion count.
- Total focus time and current streak.
- Session charts and activity heatmap.
- Focus time grouped by task.
- Session history with JSON and CSV export.
- Copyable daily focus summary.

### Sound and break tools
- Configurable ticking sounds, including separate break behavior.
- Completion chimes and optional ambient audio layers.
- Volume controls and sound previews.
- Optional desktop notifications and break suggestions.

### Floating timer
- Native always-on-top compact window.
- Multiple compact layouts: ring, rail, minimal, pill, and split.
- Optional resizing, edge snapping, opacity, and idle dimming.
- A dedicated return-to-main-view control; click-through has intentionally been removed to prevent accidental lockout.

### Appearance and customization
- Dark glassmorphism interface.
- Multiple accent-color palettes.
- Adjustable interface-surface intensity, glass blur, and ambient background effects. The native window remains opaque.
- Optional reduced-motion effects and a Windows WebView2 hardware-acceleration switch (restart required; disabling GPU acceleration may increase CPU usage).
- Resizable main window option and additional compact-window controls.

## Getting started

### Download

Download the latest Windows installer from the repository's **[Releases](../../releases)** page when a release is available.

### Run from source

#### Requirements [For building the executable yourself]

- Windows 10 or Windows 11.
- [Node.js](https://nodejs.org/) (LTS recommended).
- [Rust](https://www.rust-lang.org/tools/install) installed through `rustup`.
- Microsoft C++ Build Tools with the MSVC toolchain.
- WebView2 Runtime (normally included with supported Windows installations).

### Setup

```powershell
git clone https://github.com/InfinityX5964/PomodoroTimer.git
cd PomodoroTimer
npm install
```

Run the desktop application in development mode:

```powershell
npm run dev
```

Validate the inline JavaScript syntax:

```powershell
npm run check
```

Build the Windows application and installer:

```powershell
npm run build
```

The Tauri build output is created under `src-tauri/target/release/`, with the NSIS installer under `src-tauri/target/release/bundle/nsis/`.

## Project structure

```text
.
├── .github/
│   ├── ISSUE_TEMPLATE/
│   └── workflows/
├── docs/
│   ├── assets/                  # Website logo, favicon, and showcase image
│   ├── index.html               # GitHub Pages product website
│   └── screenshots/
├── scripts/
│   └── check-inline-js.mjs
├── src/
│   └── index.html              # UI, styles, timer logic, and application behavior
├── src-tauri/
│   ├── capabilities/           # Tauri permissions
│   ├── icons/                  # Windows and application icons
│   ├── src/                    # Rust entry points
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── README.md
```

## Data and privacy

Focus stores settings, tasks, progress, and session history locally using browser `localStorage` in the Tauri webview. The application does not currently include an account system or cloud synchronization.

The Tauri application identifier is `com.infinityx.pomodoro`. **Keep this identifier unchanged when building upgrades** if you want existing installations to continue using their current application data. Changing it can make the application appear as a separate app with a separate data store.

## Known limitations

- The current interface and application configuration target Windows desktop use.
- Data is stored locally; there is no cross-device synchronization or built-in backup service. Use the export options in Progress to save your records.
- The repository currently has a lightweight JavaScript syntax check, not a comprehensive automated test suite. Native window behavior, notifications, audio, and installer behavior still need to be tested on Windows.
- Browser-based floating-window behavior depends on browser support; the native Tauri floating window is the intended desktop experience.

## Created by InfinityX.
- Website: https://infinityx5964.github.io/Focus/
- Repository: https://github.com/InfinityX5964/Focus
- Releases: https://github.com/InfinityX5964/Focus/releases

