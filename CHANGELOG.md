# Changelog — NWD: OpenTouchBar

All notable changes to **NWD: OpenTouchBar** (*No-Waste Devices*) are documented in this file.  
Todos los cambios notables de **NWD: OpenTouchBar** se documentan en este archivo.

---

## [0.0.01-beta] - 2026-12-15

First public Beta release of **NWD: OpenTouchBar** under the **Apache License 2.0**.  
Primera versión Beta pública de **NWD: OpenTouchBar** bajo **Licencia Apache 2.0**.

### Added / Añadido
- **Identity & Packaging / Identidad y empaquetado:**
  - Rebranded as **NWD: OpenTouchBar (Beta)** (`com.nwd.opentouchbar`) with custom launcher/tray icons and `NWD-OpenTouchBar.exe` standalone Windows System Tray app (no console window in Release, single-instance lock, bundled `adb.exe`, *Start with Windows*, *Open Studio*, *Start Tablet USB*, *Install APK*).
  - Portable ZIP distribution (`scripts/package-release.ps1` -> `NWD-OpenTouchBar-v0.0.01-beta-win64.zip`).
  - **Apache License 2.0** ([LICENSE](./LICENSE)) + bilingual English/Spanish documentation ([README.md](./README.md), [README.es.md](./README.es.md)).
- **Windows Host Daemon (`daemon/` — Rust):**
  - Loopback-only HTTP + WebSocket server (`127.0.0.1:9120`) with 256-bit CSPRNG token and strict `Host`/`Origin` validation.
  - Background foreground-window watcher (`target_exes`) and open-windows inventory with WASAPI audio detection, per-app mute (`TOGGLE_APP_MUTE`), and graceful `WM_CLOSE`.
  - **28 Built-in Components (`preset`) + 14 `ActionConfig` kinds:** `shortcut`, scan-code `macro`, `targeted_shortcut`, `audio`, `audio_output`, `media`, `display` (including direct `cycle` via `DisplaySwitch.exe`), `launch_app` (automatic `.exe` + native Windows app icon extraction), `explorer`, `open_url` (first-visit favicon fetching), `radio` (Wi-Fi/Bluetooth), `system` (including UI Automation contextual `browser_back` / `browser_forward` / `browser_incognito`), `power`, and `command`.
  - **Remote Touchpad + Unicode Keyboard (`MOUSE_MOVE`, `MOUSE_BUTTON`, `MOUSE_SCROLL`, `TEXT_INPUT`, `KEY_INPUT`):** Win32 `SendInput` relative cursor, button hold/drag, horizontal/vertical wheel scrolling, and `KEYEVENTF_UNICODE` text injection.
  - Live telemetry (`CPU / RAM / GPU` with `warn`/`danger` thresholds), GSMTC media status, global accent inheritance (`inherit_global_accent`), desktop wallpaper sync, and Windows power/session/display tracking (`WM_WTSSESSION_CHANGE`, `WM_POWERBROADCAST`, `WM_ENDSESSION`).
- **Native Android Client (`android-client/` — Java API 19+, zero dependencies):**
  - Configurable multi-page grids (`1..6` rows x `1..8` cols) with `squircle`/`rounded`/`sharp` shapes, `1.5x` swipe page switching, per-profile page memory, haptic feedback (`Haptics`), and universal `disabled` visual state.
  - Top live window tabs with active accent highlight, audio/mute toggle, and long-press close; right sidebar with global inheritance and master volume slider.
  - **104 Hugeicons Free** vector drawables (`ic_lucide_*`) and smart power screensaver (wallpaper + lock icon) / status screens / blackout with USB auto-wake.
  - **Emergency Multitouch Touchpad & Remote IME Keyboard** accessible from the bottom bar (`60 Hz` delta coalescing, 1-finger tap, 2-finger scroll/right-click, double-tap drag, physical Left/Right drag buttons, sticky `Ctrl`/`Alt`/`Win`/`Shift`, arrows, and `Fn` keys).
- **OpenTouchBar Studio (`web-studio/` — React 19 + TS + Tailwind v4):**
  - **Bilingual (`EN | ES`) dashboard** with language switcher, separated *Profile* / *Button Action* / *Telemetry & Settings* views, installed Windows apps & `.exe` browser, global appearance defaults, JSON profile importer/validator, and 1-click download/copy for [`docs/ai_profilebuilder.md`](./docs/ai_profilebuilder.md).

### Known Limitations (Beta `v0.0.01`) / Limitaciones conocidas
- Windows 10/11 USB-only via `adb reverse` (Wi-Fi LAN + QR & Bluetooth RFCOMM planned in [`docs/ROADMAP.md`](./docs/ROADMAP.md)).
- Windows UAC prompts & lock screen (*Secure Desktop*) block `SendInput` at the OS security boundary.
- Some internal identifiers (`phoenixdeck-daemon`, `%APPDATA%\PhoenixDeck\config.json`, Java package `com.phoenixdeck.client`) remain for backward compatibility during Beta.
