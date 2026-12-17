🌐 **English** | [Español](./INSTALLATION.md)

# Installation & Quick Start Guide — NWD: OpenTouchBar (`v0.0.01-beta`)

This guide covers both the **no-code Portable Setup** for everyday Windows users and **building from source** for developers.

---

## 1. Quick Portable Setup (Everyday Users — No Coding Required)

### Requirements
- **Windows PC:** Windows 10 or Windows 11 (x64).
- **Android Device:** Any tablet or phone running **Android 4.4 KitKat (API 19)** or higher.
- **USB Data Cable:** Must support data transfer (charge-only cables will not detect the device).

### Steps
1. **Download & Extract:** Download `NWD-OpenTouchBar-v0.0.01-beta-win64.zip` from [GitHub Releases](https://github.com/omarbercor/NWD-OpenTouchBar/releases) and extract it (e.g. `C:\Tools\NWD-OpenTouchBar\`). Do not move `NWD-OpenTouchBar.exe` out of its folder — it uses the bundled `studio/`, `profiles/`, `android/`, and `adb/` folders alongside it.
2. **Enable USB Debugging on Your Tablet (First Time Only):**
   - Open **Settings -> About tablet**.
   - Tap **Build number** 7 times until *"You are now a developer!"* appears.
   - Open **Settings -> Developer options** and turn on **USB debugging**.
   - Plug the tablet into your PC with a USB data cable and tap **Allow** on *"Allow USB debugging?"* (check *"Always allow from this computer"*).
3. **Launch `NWD-OpenTouchBar.exe`:**
   - Double-click **`NWD-OpenTouchBar.exe`**. An icon appears in the **Windows System Tray** (bottom-right near the clock).
   - Right-click the tray icon -> **Open Studio** (or open `http://127.0.0.1:9120`).
   - Click **Install APK** (first time only) to push `NWD-OpenTouchBar-v0.0.01-beta.apk` to your tablet, then click **Start Tablet**. *(You can also trigger both directly from the tray icon menu and enable **Start with Windows**.)*

> **Where are my settings stored?** User configuration (`config.json` with your pairing token and global defaults) and custom profiles live in `%APPDATA%\PhoenixDeck\`.

---

## 2. Building from Source (Developers)

### Additional Build Prerequisites
- **Rust + Cargo** (MSVC toolchain on Windows 10/11).
- **Node.js 18+ and npm** (for **OpenTouchBar Studio**).
- **JDK 17** (e.g., Eclipse Temurin 17; required by Gradle in `android-client`).
- **Android SDK** (`compileSdk 33`, `targetSdk 33`) + Platform Tools (`adb.exe`).

> Commands below use **Windows PowerShell 5.1** syntax.

### Step 1 — Clone & Build OpenTouchBar Studio (Frontend)
```powershell
git clone https://github.com/omarbercor/NWD-OpenTouchBar.git
cd NWD-OpenTouchBar\web-studio
npm install
npm run build
cd ..
```
This outputs static assets to `web-studio\dist\`, served directly by the daemon at `http://127.0.0.1:9120`.

### Step 2 — Build the Windows Host Daemon (Rust)
```powershell
cargo build -p phoenixdeck-daemon --release
```
*(In dev mode you can omit `--release`; `start-opentouchbar.ps1` prefers `target\release\phoenixdeck-daemon.exe` and falls back to `target\debug\phoenixdeck-daemon.exe`.)*

### Step 3 — Build & Install the Android Client (`com.nwd.opentouchbar`)
1. Verify your tablet is connected as `device` (not `unauthorized`):
   ```powershell
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" devices
   ```
2. Set `JAVA_HOME` to **JDK 17**, assemble the APK, and install it:
   ```powershell
   $env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot"
   cd android-client
   .\gradlew.bat testDebugUnitTest :app:assembleDebug
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" install -r app\build\outputs\apk\debug\app-debug.apk
   cd ..
   ```

---

## 3. Daily Dev Launch Script (`start-opentouchbar.ps1`)

From the repository root:
```powershell
.\start-opentouchbar.ps1 -OpenStudio
```
Or double-click `start-opentouchbar.cmd`.

| Flag | Description |
| :--- | :--- |
| *(none)* | Stops any running daemon, verifies `web-studio\dist` and daemon binary, creates `adb reverse tcp:9120 tcp:9120`, launches **NWD: OpenTouchBar** on the tablet with the pairing token, and runs the daemon in foreground. |
| `-OpenStudio` | Opens `http://127.0.0.1:9120` in your default browser automatically. |
| `-Rebuild` | Rebuilds `web-studio` and `phoenixdeck-daemon` before launching. |
| `-NoTablet` | Skips ADB/tablet setup and starts only the Windows daemon + Studio. |

---

## 4. Manual Pairing Token & ADB Tunnel

```powershell
# Print pairing token to console
.\target\release\phoenixdeck-daemon.exe --show-token

# Create USB reverse tunnel & launch tablet app manually
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" reverse tcp:9120 tcp:9120
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" shell am start -n com.nwd.opentouchbar/com.phoenixdeck.client.ui.MainActivity --es token YOUR_PAIRING_TOKEN
```
You can also tap the gear icon in the tablet's bottom bar to enter the 64-character hex pairing token manually.

---

## 5. Troubleshooting

- **`Only one usage of each socket address ... (os error 10048)`:** Another `phoenixdeck-daemon.exe` / `NWD-OpenTouchBar.exe` is already bound to `127.0.0.1:9120`. Close it from the System Tray or run `Get-Process NWD-OpenTouchBar,phoenixdeck-daemon -ErrorAction SilentlyContinue | Stop-Process -Force`.
- **`adb.exe: no devices found` or `unauthorized`:** Ensure you are using a USB **data** cable, **USB Debugging** is enabled, and accept the RSA prompt on the tablet. If stuck, run `adb kill-server; adb start-server; adb devices`.
- **Gradle `AccessDeniedException` on Windows:** Point `$env:JAVA_HOME` to **JDK 17**, stop daemons with `.\gradlew.bat --stop`, delete `android-client\app\build`, and re-run `.\gradlew.bat :app:assembleDebug --no-daemon`.
- **App launcher button doesn't show the app icon:** Real app icons (`appicon_*.png`) are extracted automatically when `action.kind` is `"launch_app"` and `icon.asset` is `null`. Ensure `action.target` points to the real `.exe` (not a `.lnk` shortcut).
