<div align="center">

🌐 **English** | [Español](./README.es.md)

# NWD: OpenTouchBar

**Turn any old Android tablet or phone (Android 4.4 KitKat / API 19+) into an ultra-low-latency USB Touch Bar, Stream Deck alternative, macro pad, system monitor, and emergency touchpad/keyboard for Windows.**

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](./LICENSE)
[![Release](https://img.shields.io/badge/Release-v0.0.01--beta-EF4035.svg)](https://github.com/omarbercor/NWD-OpenTouchBar/releases)
[![Host](https://img.shields.io/badge/Host-Windows_10%2F11-0078D6.svg)](./docs/INSTALLATION.en.md)
[![Client](https://img.shields.io/badge/Client-Android_4.4%2B_(API_19%2B)-3DDC84.svg)](./docs/INSTALLATION.en.md)
[![Stack](https://img.shields.io/badge/Stack-Rust_%C2%B7_React_%C2%B7_Java-181A20.svg)](./docs/ARCHITECTURE.md)

*Part of **No-Waste Devices (NWD)** — open-source hardware/software projects fighting planned obsolescence by giving forgotten drawer devices a second life.*

</div>

---

## Why NWD: OpenTouchBar?

Millions of working Android tablets sit unused because their browsers and app stores feel slow. **NWD: OpenTouchBar** runs a zero-dependency native Java client compiled down to **Android 4.4 KitKat (API 19)** paired over USB with a lightweight **Rust host daemon** on Windows 10/11:

- **Automatic App-Aware Profile Switching:** Detects your active foreground Windows application (`target_exes`) and swaps button layouts instantly when you switch between *Age of Empires IV*, *VS Code*, your browser, or the desktop.
- **Multi-Page Grids with Per-App Memory:** Organize unlimited pages (`page: 0, 1, 2...`), swipe horizontally anywhere on the grid (`>= 1.5x` button width to prevent accidental flips), and return automatically to the last page you used in each app.
- **Live Windows Tabs & Per-App Audio Control:** Switch between open desktop windows right from the top bar, see which apps are playing audio (WASAPI), mute them with a tap, or close apps gracefully (`WM_CLOSE`) with a long press.
- **28 Official Presets + 14 Action Types + Real Scan-Code Macros:** Keyboard chords, hardware scan-code macros for games, background targeted shortcuts, master/mic/per-app WASAPI mute, audio output cycling, media controls, Wi-Fi/Bluetooth radios, display mode cycling, URL bookmarks (with auto-fetched favicons), browser Back/Forward context awareness, power actions, and app launchers that **extract real `.exe` icons automatically**.
- **Emergency Multitouch Touchpad & Remote Keyboard:** Launch a 60 Hz multitouch trackpad (relative move, 1-finger click, double-tap drag, 2-finger scroll & right-click, physical Left/Right drag buttons) or an Android IME + PC key bar (`Esc`, `Tab`, sticky `Ctrl`/`Alt`/`Win`/`Shift`, arrows, `F1–F12`, Unicode `KEYEVENTF_UNICODE`) straight from the bottom bar.
- **Smart Power & Lock-Screen Sync:** Shows a calm screensaver (desktop wallpaper + lock icon) when Windows locks, status icons during shutdown/restart/sleep, and blacks out the tablet screen automatically when Windows shuts down or USB disconnects — waking it cleanly on reconnect.
- **Calm-Tech Telemetry Bottom Bar:** Page dots, live Windows media title (GSMTC), fixed-width CPU / RAM / GPU metrics (subtle gray when normal, yellow on warn, red on danger), USB link status, and clock.
- **Bilingual OpenTouchBar Studio (`EN | ES`):** Built-in visual editor at `http://127.0.0.1:9120` with **104 Hugeicons Free** vector icons, installed-app picker, global/per-profile accent colors, and one-click AI prompt export.
- **Zero-Cloud USB Security:** All traffic runs over a local `adb reverse tcp:9120` USB tunnel authenticated with a 256-bit CSPRNG pairing token and strict loopback/origin validation.

---

## Tablet Interface Anatomy

```text
+-----------------------------------------------------------------------------+
| [Firefox (🔊)]  [VS Code (×)]  [Windows Terminal]  [AoE IV]                 | <- Live Window Tabs
+-------------------------------------------------------+---------------------+
|  +-----------+  +-----------+  +-----------+  +-----+ |  [ Mic ]            |
|  |  Btn 1    |  |  Btn 2    |  |  Btn 3    |  | B4  | |  [ Vol ]            |
|  +-----------+  +-----------+  +-----------+  +-----+ |  [ ||| Master Vol ] | <- Global or App
|  +-----------+  +-----------+  +-----------+  +-----+ |  [ Lock ]           |    Right Sidebar
|  |  Btn 5    |  |  Btn 6    |  |  Btn 7    |  | B8  | |                     |
|  +-----------+  +-----------+  +-----------+  +-----+ |                     |
+-------------------------------------------------------+---------------------+
| • ◦ | ▶ Active Media | CPU 14% RAM 42% GPU 51°C | 🖱 ⌨ ⚙ | 🔗 | 10:45        | <- Bottom Bar
+-----------------------------------------------------------------------------+
```

---

## Quick Start for Everyday Users (No Coding Required)

You do **not** need Rust, Node.js, or Android Studio to use **NWD: OpenTouchBar**:

1. **Download the Portable Release:** Grab `NWD-OpenTouchBar-v0.0.01-beta-win64.zip` from [GitHub Releases](https://github.com/omarbercor/NWD-OpenTouchBar/releases) and extract it to any folder (e.g., `C:\Tools\NWD-OpenTouchBar\`).
2. **Prepare Your Android Tablet (One-Time Setup):**
   - Go to **Settings -> About tablet** and tap **Build number** 7 times to enable **Developer options**.
   - Enable **USB debugging**.
   - Connect the tablet to your Windows PC with a **USB data cable** (not charge-only) and accept *"Allow USB debugging?"*.
3. **Run & Connect:**
   - Double-click **`NWD-OpenTouchBar.exe`** — it starts silently in the **Windows System Tray** (bottom-right taskbar near the clock).
   - Right-click the tray icon -> **Open Studio** (or visit `http://127.0.0.1:9120`), then click **Install APK** (first time only) followed by **Start Tablet** (also available directly from the tray menu!).

> Detailed troubleshooting and portable setup tips are in the [Installation Guide](./docs/INSTALLATION.en.md).

---

## How to Create Your Own Profiles & Button Actions

There are **three ways** to build custom profiles and macros for your games, browsers, and productivity apps:

### 1. Visually in OpenTouchBar Studio (`EN` / `ES`)
Open **`http://127.0.0.1:9120`**, switch language anytime with **`EN | ES`** in the header, and:
- Click **+ New** in the left sidebar -> select the app's `.exe` automatically using **Find App / .exe** (scans installed Windows programs and running windows — no guessing `.exe` names).
- Click any tile on the tablet preview -> choose from **28 Built-in Components (Presets)** or any of the **14 Action Types** (*Keyboard Shortcut*, *Scan-Code Macro*, *Targeted Shortcut*, *Open App*, *Open Folder*, *Open URL*, *Audio / Output*, *Media*, *Display*, *Wi-Fi/Bluetooth*, *Windows System*, *Power*, *Command*).
- Use **Record Key Combo** to capture shortcuts like `Ctrl + Shift + S` or build multi-step scan-code sequences.
- Drag & drop tiles to reorder, click **+ Add Page** for extra pages, and hit **Save to Tablet**.

### 2. Ask Any AI Chat for Free (No API Key Needed)
1. In OpenTouchBar Studio, click **Import** -> **Download `ai_profilebuilder.md`** (or **Copy Prompt**).
2. Attach [`docs/ai_profilebuilder.md`](./docs/ai_profilebuilder.md) into **Gemini**, **ChatGPT**, or **Claude**, fill in the short request block at the bottom (app name + buttons you want + layout), and copy the JSON output.
3. Paste the JSON back into Studio's **Import** modal — it validates schemas, presets, and asset references automatically before syncing to your tablet.

### 3. Author Profile JSON Directly
Use our copy-paste recipes in [`docs/ACTIONS_JSON_GUIDE.md`](./docs/ACTIONS_JSON_GUIDE.md) and the full field reference in [`docs/PROFILE_SCHEMA.md`](./docs/PROFILE_SCHEMA.md).

---

## For Developers (Build from Source & Architecture)

```text
NWD-OpenTouchBar/
├── daemon/          # Rust host daemon (Axum HTTP/WS, Win32 SendInput, WASAPI, GSMTC, NVML, UIA, Tray)
├── web-studio/      # OpenTouchBar Studio (React 19, TypeScript, Vite 6, Tailwind v4, Hugeicons, EN/ES i18n)
├── android-client/  # Native Java client (Android API 19+, zero external dependencies, custom RFC 6455 WS)
├── profiles/        # Default starter profiles (default, browser, vscode, aoe4)
├── scripts/         # Packaging (package-release.ps1), Hugeicons Android generator, <=200 line checker
└── docs/            # Architecture, PRD, Schema, Actions Guide, Installation (EN/ES), Roadmap
```

### Quick Developer Build Commands (PowerShell)
```powershell
git clone https://github.com/omarbercor/NWD-OpenTouchBar.git
cd NWD-OpenTouchBar

# 1. Build Web Studio & run Rust daemon tests
cd web-studio; npm install; npm run build; cd ..
cargo test -p phoenixdeck-daemon

# 2. Build & install Android APK (JDK 17 required)
$env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot"
cd android-client; .\gradlew.bat testDebugUnitTest :app:assembleDebug; cd ..

# 3. Launch everything in dev mode
.\start-opentouchbar.ps1 -OpenStudio
```

All source files follow our **`<= 200` lines per file** modularity rule (`node scripts/check-line-limits.mjs`). Read [`CONTRIBUTING.md`](./CONTRIBUTING.md) and [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) before opening a PR.

---

## Future Features (Roadmap)

Highlights planned for upcoming releases (see full backlog in [`docs/ROADMAP.md`](./docs/ROADMAP.md)):

- **Wireless Mode (Wi-Fi LAN + QR Pairing & Bluetooth RFCOMM):** Use your tablet untethered from across the room or couch by scanning a QR code in Studio.
- **Reusable Sidebar Presets:** Create named sidebars (e.g., *"Gaming Sidebar"*, *"Editing Sidebar"*) and assign them across multiple profiles.
- **Live Edit Preview Mode:** Real-time visual preview on the tablet while editing in Studio with a subtle *Live Editing* border indicator.
- **Per-App Volume Slider & Bottom-Bar Play/Pause:** Control active app WASAPI volume directly from the sidebar and toggle media playback straight from the bottom bar title.
- **Launch App `.exe` Picker & Profile Duplication:** Visual `.exe` browser inside `launch_app` actions and one-click profile cloning / cross-page button copying.
- **Keep Awake (*Caffeine*) & Per-Profile Screen Brightness:** Prevent Windows sleep from a deck toggle and customize tablet brightness and screensavers (*Braun clock*, *gallery*, *black*) per profile.
- **MCP Server (`opentouchbar-mcp`):** Allow desktop AI assistants (Claude Desktop, Cursor, Gemini CLI, etc.) to inspect and generate profiles directly over the local API.
- **Community Theme Packs (`.otbpack`), Windows Setup Installer (`.msi`/`Setup.exe`), and Multi-Tablet Support.**

---

## Documentation Index

| Document | Audience | Description |
| :--- | :--- | :--- |
| [Installation Guide (EN)](./docs/INSTALLATION.en.md) · [(ES)](./docs/INSTALLATION.md) | Everyone | Portable quick start, source build steps, `start-opentouchbar.ps1`, and troubleshooting. |
| [AI Profile Builder (`ai_profilebuilder.md`)](./docs/ai_profilebuilder.md) | Everyday Users | Prompt + specification to attach to any AI chat to generate valid JSON profiles. |
| [Actions JSON Guide](./docs/ACTIONS_JSON_GUIDE.md) | Power Users | Ready-to-copy JSON recipes for all 14 action types, scan-code macros, and key names. |
| [Profile & Theme Schema](./docs/PROFILE_SCHEMA.md) | Power Users / Devs | Field-by-field reference for profiles, themes, sidebars, global config, and 104 icons. |
| [Architecture Reference](./docs/ARCHITECTURE.md) | Developers | 3-layer design, REST endpoints `/api/v1/*`, WebSocket protocol `/ws`, and security model. |
| [Roadmap & Backlog](./docs/ROADMAP.md) | Everyone | Completed features, post-beta priorities, and OS constraints. |
| [Contributing (EN)](./CONTRIBUTING.md) · [(ES)](./CONTRIBUTING.es.md) | Contributors | `<= 200` line rule, tests, adding icons/actions, and PR hygiene. |
| [Changelog](./CHANGELOG.md) | Everyone | `v0.0.01-beta` release notes and known beta limitations. |

---

## FAQ & Known Limitations

- **Does it require internet or cloud accounts?** No. Everything runs 100% locally on your PC and USB-connected tablet.
- **Why does my tablet say `no devices found`?** Some cables only carry power (charging). Try a verified **USB data cable**, enable **USB Debugging**, and accept the RSA prompt on the tablet.
- **Can Touchpad/Keyboard unlock the Windows lock screen or click UAC prompts?** Windows intentionally isolates the Secure Desktop (lock screen / UAC elevation prompts) from standard user-mode `SendInput` APIs. Once unlocked, input works across normal desktop apps and browsers.

---

## License

Licensed under the **Apache License, Version 2.0** — see [LICENSE](./LICENSE) for full terms.
Repository: [https://github.com/omarbercor/NWD-OpenTouchBar](https://github.com/omarbercor/NWD-OpenTouchBar)
