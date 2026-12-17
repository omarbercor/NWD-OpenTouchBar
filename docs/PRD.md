# Product Requirements Document (PRD): PhoenixDeck

## 1. Project Overview, Mission & Core Philosophy
**PhoenixDeck** is an open-source, zero-subscription, low-latency contextual macro deck, universal **PC Touch Bar**, hardware telemetry monitor, and ambient desk display engineered to give legacy Android tablets (Android 4.4–7.0+, initially tested on the Lenovo TB-7504X) a second life as dedicated desktop peripherals—actively combating e-waste and planned obsolescence.

### Dual Distribution Model
1. **Open Source (GitHub — MIT License):**
   - Full source code (`daemon/`, `web-studio/`, `android-client/`), canonical JSON Schemas (`schemas/`), versioned plugin specification, and a community-contributed `profiles/` repository.
2. **Plug-and-Play End-User Releases (GitHub Actions):**
   - Prebuilt Windows releases (`PhoenixDeck-Windows-x64.zip` / installer `.exe`) bundling `phoenixdeck.exe` (with the Web Studio embedded), minimal official `adb` binaries, and `phoenixdeck-client.apk` (`< 3 MB`).
   - **1-Click Automatic USB Setup:** Once USB Debugging is enabled on the tablet, PhoenixDeck automatically installs the APK (`adb install -r`), establishes the USB tunnel (`adb reverse`), hands off the pairing token, and launches the client without manual CLI steps.

### Core Engineering Pillars
1. **Security by Design:**
   - Local-first architecture with zero cloud dependencies or external telemetry.
   - Binds HTTP and WebSocket servers strictly to loopback (`127.0.0.1:9120`), preventing unauthorized LAN exposure.
   - Shared-secret pairing tokens generated on first run and handed off over USB ADB to reject rogue local processes.
   - Strict `Host` / `Origin` header validation and session-token authentication on `/api/v1/*` routes to mitigate CSRF and DNS rebinding attacks.
   - Strict input sanitization, schema validation, and zip-slip / path-traversal protection on `.pdpack` / `.zip` imports and asset uploads; arbitrary `command` execution disabled by default and external plugins require explicit user opt-in for declared permissions.
2. **Legacy Compatibility:**
   - Zero reliance on modern Android `System WebView`, Google Play Services, Jetpack Compose, or `minSdk 21+` libraries (such as OkHttp 4+).
   - Targets Android `minSdkVersion 19` (Android 4.4 KitKat) through Android 14+, optimized for 1–2 GB RAM devices (e.g., MediaTek MT8735) using pure native Android Views (`GridLayout` / `Canvas`), a lightweight RFC 6455 WebSocket client (`java.net.Socket` / `Java-WebSocket`), and streaming `HttpURLConnection` asset downloads.
   - R8-shrunk APK footprint under `3 MB`, with responsive multi-resolution and multi-orientation scaling (from 7" `1024x600` tablets to 10"+ slates and repurposed phones).
3. **Versatility & Context Awareness:**
   - Functions seamlessly as a universal **PC Touch Bar** for daily productivity (browsers, *VS Code*, *Photoshop*, Office), a gaming macro deck (*Age of Empires IV*, *GTA V*), a live hardware telemetry monitor, a silent background communication/audio controller (muting *Zoom* or system mic mid-game), and an ambient desk display (Braun-style clock or photo frame) when idle.
   - Supports dynamic themes and per-application wallpapers cached locally on the tablet for instant (`< 50 ms`) visual transitions.
4. **Versioned Modularity & Community Extensibility:**
   - Strict internal Rust trait boundaries paired with versioned external extension contracts (Profile Packs, JSON-RPC external plugins, and Idle Screensaver renderers) so community contributions remain compatible across core engine upgrades.
5. **Clean Code & Atomic Development Standards:**
   - Enforces Single Responsibility Principle (SRP), focused files (`< 250` lines/file where practical), strict typing (`serde` schemas, TypeScript strict mode, Kotlin null-safety), zero `.unwrap()` in production Rust paths, typed errors (`thiserror` / `anyhow`), structured logging (`tracing`), and automated unit/security tests at every phase.

---

## 2. Modern GitHub Monorepo & Directory Structure

```text
phoenix-deck/
├── .github/
│   ├── workflows/                 # CI/CD: tests, clippy, .exe + .apk builds & GitHub Releases
│   ├── ISSUE_TEMPLATE/            # Bug report, feature request & plugin/profile templates
│   └── PULL_REQUEST_TEMPLATE.md
├── docs/
│   ├── PRD.md                     # Canonical Product Requirements Document
│   ├── ROADMAP.md                 # Living milestones, action catalog & future feature backlog
│   ├── ARCHITECTURE.md            # System architecture diagrams & ADRs
│   ├── PROTOCOL.md                # WebSocket + HTTP /api/v1/* wire specification
│   └── PLUGIN_SPEC.md             # External JSON-RPC plugin & .pdpack specification
├── schemas/
│   ├── profile.schema.json        # Canonical profile JSON Schema
│   ├── pdpack-manifest.schema.json# Portable .pdpack bundle manifest schema
│   └── plugin.schema.json         # External plugin manifest & permissions schema
├── daemon/                        # Rust Windows Host Agent (modular workspace)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                # Entrypoint & lifecycle orchestration
│       ├── config/                # App settings, pairing token & profile persistence
│       ├── core/                  # Domain models, event bus & trait boundaries
│       ├── transport/             # Multi-device ADB watchdog & WS server (127.0.0.1:9120)
│       ├── watcher/               # Foreground .exe detector & Win32 session/idle thread
│       ├── actions/               # Built-in ActionPlugin implementations
│       ├── telemetry/             # Built-in TelemetryProvider collectors
│       ├── assets/                # Per-device image resizing & SHA-256 cache manifest
│       ├── plugins/               # Out-of-process JSON-RPC plugin host & permission gate
│       ├── api/                   # Local HTTP /api/v1/* REST & asset streaming endpoints
│       └── tray/                  # Windows System Tray integration
├── web-studio/                    # Local Visual Configurator (Atomic React + TS + Tailwind)
│   ├── package.json
│   └── src/
│       ├── atoms/                 # Primitive UI elements (buttons, inputs, LEDs, badges)
│       ├── molecules/             # Composite controls (macro recorder, theme picker, metric bar)
│       ├── organisms/             # Feature blocks (grid canvas, onboarding wizard, process picker)
│       ├── templates/             # Studio workspace layouts
│       ├── hooks/                 # WebSocket & REST /api/v1/* state hooks
│       └── types/                 # Strict TypeScript interfaces mirroring schemas/
├── android-client/                # Legacy-Compatible Native Android APK (minSdk 19)
│   ├── build.gradle
│   └── app/src/main/java/com/phoenixdeck/client/
│       ├── network/               # Lightweight WS client, HTTP asset streamer & token auth
│       ├── storage/               # SHA-256 local file cache in context.filesDir
│       ├── ui/                    # Pure native GridLayout renderer & custom theme drawables
│       ├── idle/                  # IdleRenderer contract (Braun clock, photo frame, ambient)
│       └── system/                # Kiosk immersive mode, power/backlight & thermal guard
├── profiles/                      # Official & community starter profiles
│   ├── default.json
│   ├── productivity.json
│   ├── aoe4.json
│   ├── gtav.json
│   ├── photoshop.json
│   ├── vscode.json
│   └── zoom.json
├── LICENSE                        # MIT License
├── CONTRIBUTING.md                # Contributor, profile pack & plugin authoring guide
├── CHANGELOG.md                   # Semantic version history
└── README.md                      # Overview, downloads, quick-start & architecture diagram
```

---

## 3. Component Specifications

### 3.1. `daemon` (Rust — Windows 10/11 x64 Host Agent)
**Target:** Windows 10/11 (x64), compiled into a single standalone `.exe` embedding the built `web-studio` assets via `rust-embed`.

#### Built-in Trait Boundaries
- **`ActionPlugin` Trait:**
  ```rust
  #[async_trait]
  pub trait ActionPlugin: Send + Sync {
      fn kind(&self) -> &'static str;
      async fn execute(
          &self,
          payload: &serde_json::Value,
          ctx: &ExecutionContext,
      ) -> anyhow::Result<()>;
  }
  ```
  Built-in action plugins:
  - `shortcut`: Single key or chord (`Ctrl+0`, `Alt+A`).
  - `macro`: Timed sequence of hardware scan-code events (`tap`, `down`, `up`, `delay_ms`) dispatched via Win32 `SendInput` (`KEYEVENTF_SCANCODE`) so DirectX/fullscreen games (*Age of Empires IV*, *GTA V*) register inputs reliably.
  - `audio`: Native **Windows Core Audio API** (`IAudioSessionManager2` / `ISimpleAudioVolume` / `IAudioEndpointVolume`) to mute or adjust the system microphone or a specific target process (e.g., `Zoom.exe`) silently in the background without stealing focus from fullscreen games.
  - `targeted_shortcut`: Focus-aware or background window message shortcut for borderless/windowed applications. *(Documented Windows limitations: UIPI blocks injection into elevated processes unless the daemon shares elevation, exclusive fullscreen games drop focus on `SetForegroundWindow`, and kernel-level anti-cheats may filter synthesized input.)*
  - `media`: System master volume and media transport controls.
  - `command`: User-approved local script/executable trigger (disabled by default until explicitly enabled in `config.json`).

- **`TelemetryProvider` Trait:**
  Modular collectors emitting standardized metric key-value maps every `1000 ms`:
  - `CpuRamCollector` (`sysinfo` / Windows PDH): `cpu_percent`, `ram_percent`, `ram_used_gb`.
  - `GpuCollector`: NVIDIA GPU telemetry via `nvml-wrapper` (`gpu_percent`, `gpu_temp_c`, `vram_percent`) with graceful `null` / `N/A` fallback when unavailable. Optional external bridge plugin for **LibreHardwareMonitor** / **HWiNFO** to expose AMD/Intel GPU or CPU package temperatures without bundling vulnerable kernel drivers (such as `WinRing0`).
  - `NetworkCollector`: `net_down_kbps`, `net_up_kbps`.

- **`TransportLayer` & Multi-Device ADB Manager:**
  - Tracks multiple simultaneously connected tablets keyed by `adb serial`, recording each device's reported `screen` dimensions so wallpaper resizing is tailored per tablet.
  - Supports 1-click APK installation (`adb -s <serial> install -r phoenixdeck-client.apk`).
  - Automatically establishes and recovers `adb -s <serial> reverse tcp:9120 tcp:9120`.
  - Launches and pairs the client with zero manual typing via `adb -s <serial> shell am start -n com.phoenixdeck.client/.MainActivity --es token <pairing_token>`.
  - Secondary Wi-Fi transport planned as an optional fallback layer.

- **Dedicated Win32 Event Thread, Context Watcher & Local API:**
  - **Win32 Event Thread:** Isolates the Windows message pump (System Tray icon/menu, `WM_WTSSESSION_CHANGE` for lock/unlock/sleep/shutdown, and user idle detection via `GetLastInputInfo`) from the Tokio async runtime.
  - **Context Watcher:** Polls `GetForegroundWindow` -> `QueryFullProcessImageNameW` every `350 ms`, updating each connected tablet's active profile on `.exe` match or reverting to `default.json`.
  - **Local REST API (`/api/v1/*`):** Enforces `Host`/`Origin` allow-listing, session token auth, and JSON Schema validation against `schemas/*.json`.

---

### 3.2. `web-studio` (Local Visual Configurator)
**Target:** Modern desktop browsers at `http://127.0.0.1:9120` (zero RAM overhead when the tab is closed).  
**Design Aesthetic:** Tactile industrial minimalism inspired by Logi Options+ and Braun / Teenage Engineering hardware.

#### Functional Requirements
- **Strict Atomic Design:** Organized strictly into `atoms/`, `molecules/`, `organisms/`, and `templates/`.
- **USB Onboarding & 1-Click Setup:** 3-step visual guide for enabling USB Debugging on legacy Android tablets plus a 1-click **Install & Pair Tablet** flow.
- **Multi-Device Profile Assignment:** Bind different profiles per connected tablet (e.g., 7" tablet for game macros, 10" tablet for telemetry/Touch Bar).
- **Process Picker:** Lists running Windows processes and installed `.exe` targets for automatic context switching.
- **Drag-and-Drop Responsive Grid Canvas:** Configurable rows/columns per profile (`4x2` large touch targets for gaming, `6x3` dense layouts for editing tools), supporting `1x1`, `2x1`, and `2x2` spans and live telemetry widgets.
- **Interactive Macro Recorder:** Captures physical keystrokes and millisecond delays in-browser, complemented by a special-key picker and an optional daemon Win32 capture endpoint for browser-intercepted system chords (`Win`, `Alt+Tab`, `Ctrl+W`, `F5`).
- **Theme, Idle & Wallpaper Pipeline:** Configures per-profile themes and idle screensavers; uploads wallpapers resized/compressed server-side (`image` crate) to match each connected tablet's exact screen resolution.
- **Portable `.pdpack` Bundles:** Imports and exports `.pdpack` (`.zip`) bundles with strict manifest/schema validation and zip-slip protection.

---

### 3.3. `android-client` (Legacy-Compatible Native APK)
**Target:** Android 4.4 (`API 19`) through Android 14+, `< 3 MB` R8-shrunk APK.

#### Key Capabilities
- **Zero-Bloat Native UI:** Pure Android Views (`GridLayout`, custom `View` / `Canvas` drawables) with hardware-accelerated touch feedback, responsive scaling across screen sizes/orientations, zero Jetpack Compose, zero `WebView`, zero Google Play Services, and zero `minSdk 21+` dependencies.
- **Streaming Binary Asset Cache:** Uses `HttpURLConnection` to stream wallpapers and icons directly to `context.filesDir` verified by SHA-256 (eliminating Base64 JSON decoding spikes and `OutOfMemoryError` crashes on 1 GB RAM devices). Profile switches over USB transmit `< 100 bytes` and render locally in `< 50 ms`.
- **Kiosk & Power State Machine:**
  - `ACTIVE`: Sticky immersive fullscreen (`SYSTEM_UI_FLAG_IMMERSIVE_STICKY`), `FLAG_KEEP_SCREEN_ON`, and active theme brightness.
  - `IDLE`: Engages the configured `IdleRenderer` screensaver when the PC is idle (built-in **Braun / Dieter Rams minimalist clock**, **Photo Frame** cycling locally cached images, **Ambient Telemetry**, or **Screen Off**), with optional subtle periodic pixel-shift to reduce burn-in on OLED displays.
  - `DIM`: Lowers window brightness (`screenBrightness = 0.01f`) with a dark dimming overlay.
  - `SLEEP`: **Clears `FLAG_KEEP_SCREEN_ON`** so IPS/LCD backlights physically turn off via Android display timeout when Windows locks or sleeps, waking cleanly on `ACTIVE`.
- **Battery Health Guard:** Periodically sends `battery_pct`, `battery_temp_c`, and `is_charging` to the daemon; triggers an on-screen and desktop thermal alert if battery temperature reaches `>= 42°C`. *(Hardware charging cutoff is outside standard Android permissions and is reserved as an optional future module for rooted devices only.)*

---

## 4. Extensibility Standard, Version Compatibility & Future AI/MCP Readiness

To allow the community to build and share extensions safely without forking or breaking the core engine, PhoenixDeck defines three versioned extension tiers:

### Tier 1 — Profile Packs (`.pdpack`)
- Portable `.zip` archive containing `manifest.json` (`schema_version`), `profile.json`, icons, and wallpapers (e.g., *Photoshop Touch Bar*, *Age of Empires IV — Jin Dynasty*).
- **Zero executable code:** 100% declarative and safe to share and import from the community.

### Tier 2 — External Plugins (Out-of-Process JSON-RPC over `stdio`)
- Self-contained directory with `plugin.json` (`plugin_api: "1.0"`, plugin SemVer, declared `permissions`, provided `actions` and/or `telemetry` metrics) and an executable or script in any language (Rust, Python, Node, Go).
- **Why JSON-RPC over `stdio`:**
  - Avoids Rust ABI / dynamic library (`.dll`) breakage across compiler and core releases.
  - Process isolation ensures a crashing third-party plugin never crashes `daemon`.
  - Declared permissions let users review capabilities before enabling a plugin.

### Tier 3 — Idle Modes / Screensavers (`IdleRenderer`)
- Modular native Android renderers (Braun clock, photo frame, ambient telemetry) paired with declarative configuration schemas so new community desk clock themes or screensavers can be added cleanly.

### Versioning & Compatibility Guarantees
- Independent semantic versions for `schema_version`, `protocol_version`, `plugin_api`, and HTTP `/api/v1/*`.
- Additive, backward-compatible changes within the same major version (`1.x` plugins work on any `1.y` daemon); automated schema migrations when major versions advance.

### Future AI & MCP Readiness
- Canonical JSON Schemas in `schemas/*.json` combined with the versioned local REST API (`/api/v1/*`) allow a thin future **`phoenixdeck-mcp`** server (Phase 5) to expose profile creation, validation, and live tablet deployment as MCP tools—enabling users to ask an AI assistant to generate complete game or app profiles (e.g., *"Create an Age of Empires IV Jin Dynasty macro deck"*) directly into their connected tablet.

---

## 5. Canonical Protocol & Data Schemas

### 5.1. Profile Schema (`profiles/aoe4.json`)
```json
{
  "schema_version": 1,
  "id": "aoe4",
  "name": "Age of Empires IV",
  "target_exe": "RelicCardinal.exe",
  "grid": { "rows": 2, "cols": 4, "gap_px": 12 },
  "idle_mode": { "renderer": "braun_clock", "after_seconds": 300 },
  "theme": {
    "background_asset": "aoe4_bg.jpg",
    "background_hash": "sha256_hex",
    "overlay_opacity": 0.45,
    "accent_color": "#D4AF37",
    "font_style": "monospace"
  },
  "items": [
    {
      "id": "btn_tc_villagers",
      "row": 0,
      "col": 0,
      "row_span": 1,
      "col_span": 1,
      "type": "button",
      "label": "ALL TC + VILLAGERS",
      "icon": "villager.png",
      "icon_hash": "sha256_hex",
      "action": {
        "kind": "macro",
        "steps": [
          { "key": "H", "event": "tap", "delay_ms": 40 },
          { "key": "Q", "event": "tap", "delay_ms": 30 },
          { "key": "Q", "event": "tap", "delay_ms": 30 },
          { "key": "Q", "event": "tap", "delay_ms": 30 }
        ]
      }
    },
    {
      "id": "btn_traders",
      "row": 0,
      "col": 1,
      "row_span": 1,
      "col_span": 1,
      "type": "button",
      "label": "TRADE CARAVAN (0)",
      "icon": "caravan.png",
      "icon_hash": "sha256_hex",
      "action": {
        "kind": "shortcut",
        "keys": ["0"]
      }
    },
    {
      "id": "btn_zoom_mute",
      "row": 1,
      "col": 3,
      "row_span": 1,
      "col_span": 1,
      "type": "button",
      "label": "ZOOM MUTE",
      "icon": "mic_off.png",
      "icon_hash": "sha256_hex",
      "action": {
        "kind": "audio",
        "target": "process",
        "target_exe": "Zoom.exe",
        "operation": "toggle_mute"
      }
    },
    {
      "id": "widget_telemetry",
      "row": 1,
      "col": 0,
      "row_span": 1,
      "col_span": 2,
      "type": "telemetry",
      "metrics": ["cpu_percent", "gpu_temp_c", "ram_percent"]
    }
  ]
}
```

### 5.2. WebSocket Wire Protocol (`protocol_version: 1`)
- **Client -> Daemon:**
  - `{"type": "HELLO", "protocol_version": 1, "token": "<pairing_token>", "device_id": "adb_serial", "device_model": "Lenovo TB-7504X", "android_sdk": 24, "screen": "1024x600"}`
  - `{"type": "REQUEST_PROFILE", "profile_id": "aoe4"}`
  - `{"type": "TRIGGER_ACTION", "profile_id": "aoe4", "item_id": "btn_tc_villagers", "event": "tap"}` *(supports `"tap" | "down" | "up"`)*
  - `{"type": "DEVICE_STATUS", "battery_pct": 80, "battery_temp_c": 34.5, "is_charging": true}`
- **Daemon -> Client:**
  - `{"type": "HELLO_ACK", "protocol_version": 1, "device_id": "adb_serial"}`
  - `{"type": "SYNC_MANIFEST", "profiles": [{"id": "default", "hash": "sha256_hex"}], "assets": [{"filename": "aoe4_bg.jpg", "hash": "sha256_hex"}]}`
  - `{"type": "PROFILE_DATA", "profile": { ... }}`
  - `{"type": "SWITCH_PROFILE", "profile_id": "aoe4"}`
  - `{"type": "ACTION_ACK", "item_id": "btn_tc_villagers", "ok": true}`
  - `{"type": "TELEMETRY", "metrics": {"cpu_percent": 42, "gpu_temp_c": 64, "ram_percent": 58}}`
  - `{"type": "POWER_STATE", "state": "ACTIVE", "idle_mode": "braun_clock"}` *(states: `"ACTIVE" | "IDLE" | "DIM" | "SLEEP"`)*

### 5.3. HTTP Asset & Studio REST API (`/api/v1/*`)
- **Binary Asset Streaming:**
  - `GET /api/v1/assets/{filename}?device_id={id}` — Streams resized image binary with `Authorization: Bearer <token>` and `X-Asset-Sha256` integrity header.
- **Studio & Management Endpoints:**
  - `GET / PUT / POST / DELETE /api/v1/profiles` (validated against `schemas/profile.schema.json`)
  - `POST /api/v1/profiles/import` & `GET /api/v1/profiles/{id}/export` (`.pdpack` bundles)
  - `GET /api/v1/devices` & `POST /api/v1/devices/{serial}/setup` (1-click APK install & pairing)
  - `GET /api/v1/processes` (active Windows `.exe` list)
  - `POST /api/v1/recorder/capture` (optional Win32 key capture for system chords)

---

## 6. Phased Execution Roadmap & Quality Gates

### Cross-Phase Engineering Standards
- **Focused Modules:** Keep Rust modules, React components, and Kotlin/Java classes modular (`< 250` lines/file where practical).
- **Strict Error Handling:** Zero `.unwrap()` in production Rust paths; typed errors (`thiserror` / `anyhow`) and `tracing` logs.
- **Mandatory Verification:** Every phase includes automated unit/integration tests covering schema parsing, security boundaries (token auth, `Origin`/`Host` check, path traversal), and action dispatching before proceeding.

### Phase 1: Modular Rust Core Daemon (`daemon/`) & Schemas (`schemas/`)
- Scaffold Cargo workspace, canonical `schemas/*.json`, and modular crate layout (`config`, `core`, `transport`, `watcher`, `actions`, `telemetry`, `assets`, `plugins`, `api`).
- Implement `ActionPlugin` trait with `shortcut`, `macro` (Win32 `SendInput` scan codes), `audio` (Windows Core Audio API), and `targeted_shortcut`.
- Implement `127.0.0.1:9120` multi-device WebSocket + authenticated `/api/v1/*` HTTP server, foreground `.exe` watcher, and starter profiles (`default`, `productivity`, `aoe4`, `gtav`).
- **Gate:** `cargo test` and `cargo clippy -- -D warnings` pass cleanly; live `.exe` profile switching, Core Audio mute, and macro execution verified on Windows.

### Phase 2: Legacy Native Android Client (`android-client/`)
- Scaffold Gradle project (`minSdk 19`, `targetSdk 33`, pure Android Views, zero Compose/WebView/OkHttp4).
- Implement `network` (WS + `HttpURLConnection` streaming), `storage` (SHA-256 `filesDir` cache), `ui` (responsive `GridLayout` + custom theme renderer), `idle` (`IdleRenderer` with Braun clock & photo frame), and `system` (immersive mode, `SLEEP` backlight release, thermal guard).
- **Gate:** Gradle CLI builds release APK (`< 3 MB`), connects over `adb reverse`, caches assets via HTTP streaming, renders idle modes, and triggers real Windows actions from the Lenovo TB-7504X.

### Phase 3: Atomic Web Configuration Studio (`web-studio/`)
- Scaffold React + TypeScript + Tailwind SPA strictly in `atoms/`, `molecules/`, `organisms/`, and `templates/`.
- Implement 3-step USB onboarding wizard, multi-device profile mapper, process picker, drag-and-drop grid builder, macro recorder, Rust-backed wallpaper resizer, and `.pdpack` import/export.
- Embed production build into `daemon` via `rust-embed`.
- **Gate:** Full round-trip test creating/editing a profile at `http://127.0.0.1:9120` and verifying instant rendering on the connected tablet.

### Phase 4: Tray, 1-Click ADB Installer, Plugin SDK & Community Release
- Implement dedicated Win32 event thread for System Tray, startup registration, and `WM_WTSSESSION_CHANGE` / idle detection.
- Implement 1-click `adb install -r` + automatic device/tunnel recovery loop.
- Implement Tier 2 External Plugin Host (`plugin_api: "1.0"` JSON-RPC over `stdio`).
- Configure GitHub Actions CI/CD to run checks and publish plug-and-play Windows release bundles (`.exe` + `adb` + `.apk`), alongside `README.md`, `CONTRIBUTING.md`, `docs/PROTOCOL.md`, and `docs/PLUGIN_SPEC.md`.

### Phase 5 (Future): AI & MCP Integration (`phoenixdeck-mcp`)
- Build lightweight MCP server wrapping `schemas/*.json` and `/api/v1/*` so AI assistants can generate, validate, and deploy custom profiles directly to connected tablets.
