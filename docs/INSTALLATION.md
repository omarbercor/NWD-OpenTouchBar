🌐 [English](./INSTALLATION.en.md) | **Español**

# Guía de Instalación y Arranque — NWD: OpenTouchBar (`v0.0.01-beta`)

Esta guía cubre tanto la **instalación rápida portable** (sin programar) como la **compilación desde código fuente** para desarrolladores.

---

## 1. Instalación rápida portable (usuarios sin conocimientos técnicos)

### Requisitos
- **PC Host:** Windows 10 u 11 (x64).
- **Tablet / Teléfono Android:** Android **4.4 (API 19)** o superior.
- **Cable USB de datos** (un cable de solo carga no detectará la tablet).

### Pasos
1. **Descarga y descomprime:** Descarga `NWD-OpenTouchBar-v0.0.01-beta-win64.zip` desde [GitHub Releases](https://github.com/omarbercor/NWD-OpenTouchBar/releases) y descomprímelo en cualquier carpeta (p. ej. `C:\Apps\NWD-OpenTouchBar\`). No saques `NWD-OpenTouchBar.exe` de su carpeta, ya que utiliza las subcarpetas `studio/`, `profiles/`, `android/` y `adb/` incluidas junto al ejecutable.
2. **Activa la Depuración USB en tu tablet (solo la primera vez):**
   - Abre **Ajustes -> Acerca de la tablet**.
   - Pulsa 7 veces seguidas en **Número de compilación** hasta ver el mensaje de desarrollador.
   - Entra a **Ajustes -> Opciones de desarrollador** y activa **Depuración USB**.
   - Conecta la tablet al PC con el cable USB de datos y pulsa **Permitir** en *"¿Permitir depuración USB?"* (marca *"Permitir siempre desde este ordenador"*).
3. **Ejecuta `NWD-OpenTouchBar.exe`:**
   - Haz doble clic en **`NWD-OpenTouchBar.exe`**. Aparecerá su icono en la **bandeja del sistema de Windows** (abajo a la derecha, junto al reloj).
   - Haz clic derecho en el icono -> **Abrir Studio** (o entra a `http://127.0.0.1:9120`).
   - Pulsa **Instalar APK** (solo la primera vez) para instalar `NWD-OpenTouchBar-v0.0.01-beta.apk` en la tablet y luego **Iniciar Tablet**. *(También puedes hacerlo directo desde el menú de la bandeja y activar **Iniciar con Windows**.)*

> **¿Dónde se guardan mis perfiles y configuración?** La configuración (`config.json` con tu token y valores globales) y los perfiles editados se almacenan en `%APPDATA%\PhoenixDeck\`.

---

## 2. Compilación e instalación desde código fuente (desarrolladores)

### Herramientas adicionales necesarias
- **Rust + Cargo** (toolchain MSVC en Windows).
- **Node.js 18+ y npm** (para **OpenTouchBar Studio**).
- **JDK 17** (p. ej. Eclipse Temurin 17; requerido por Gradle en `android-client`).
- **Android SDK** (`compileSdk 33`, `targetSdk 33`) y Platform Tools (`adb.exe`).

> Los comandos usan sintaxis de **Windows PowerShell 5.1**.

### Paso 1 — Clonar y compilar OpenTouchBar Studio (Frontend)
```powershell
git clone https://github.com/omarbercor/NWD-OpenTouchBar.git
cd NWD-OpenTouchBar\web-studio
npm install
npm run build
cd ..
```
Esto genera los archivos estáticos en `web-studio\dist\`, que el daemon sirve directamente desde `http://127.0.0.1:9120`.

### Paso 2 — Compilar el daemon de Windows (Backend Rust)
```powershell
cargo build -p phoenixdeck-daemon --release
```
*(Si prefieres compilar en modo desarrollo, omite `--release`; `start-opentouchbar.ps1` detecta `target\release\phoenixdeck-daemon.exe` primero y, si no existe, usa `target\debug\phoenixdeck-daemon.exe`.)*

### Paso 3 — Compilar e instalar la app Android (`com.nwd.opentouchbar`)
1. Conecta tu tablet por USB y verifica que aparezca como `device` (no `unauthorized`):
   ```powershell
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" devices
   ```
2. Apunta `JAVA_HOME` a **JDK 17**, ejecuta las pruebas, compila el APK e instálalo:
   ```powershell
   $env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot"
   cd android-client
   .\gradlew.bat testDebugUnitTest :app:assembleDebug
   & "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" install -r app\build\outputs\apk\debug\app-debug.apk
   cd ..
   ```

---

## 3. Arranque diario rápido en desarrollo

Desde la raíz del repositorio ejecuta:
```powershell
.\start-opentouchbar.ps1 -OpenStudio
```
O haz doble clic en `start-opentouchbar.cmd`.

| Parámetro | Descripción |
| :--- | :--- |
| *(sin flags)* | Detiene instancias previas, verifica `web-studio\dist` y el binario del daemon, crea el túnel `adb reverse tcp:9120 tcp:9120`, lanza **NWD: OpenTouchBar** en la tablet con su `pairing_token` actual y deja el daemon corriendo en primer plano. |
| `-OpenStudio` | Abre automáticamente `http://127.0.0.1:9120` en tu navegador predeterminado al arrancar. |
| `-Rebuild` | Fuerza `npm run build` en `web-studio` y `cargo build -p phoenixdeck-daemon` antes de iniciar. |
| `-NoTablet` | Omite los pasos de ADB/tablet y arranca únicamente el daemon y OpenTouchBar Studio en PC. |

---

## 4. Conexión manual de la tablet y Token de emparejamiento

```powershell
# Ver el token en consola al arrancar
.\target\release\phoenixdeck-daemon.exe --show-token

# Configurar el túnel USB y abrir la app manualmente con token
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" reverse tcp:9120 tcp:9120
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" shell am start -n com.nwd.opentouchbar/com.phoenixdeck.client.ui.MainActivity --es token TU_PAIRING_TOKEN
```
También puedes introducir el token de 64 caracteres hexadecimales desde el icono de engranaje en la barra inferior de la tablet.

---

## 5. Solución de problemas frecuentes

- **`Only one usage of each socket address ... (os error 10048)`:** Ya hay otra instancia de `NWD-OpenTouchBar.exe` / `phoenixdeck-daemon.exe` ocupando `127.0.0.1:9120`. Ciérrala desde la bandeja del sistema o ejecuta `Get-Process NWD-OpenTouchBar,phoenixdeck-daemon -ErrorAction SilentlyContinue | Stop-Process -Force`.
- **`adb.exe: no devices found` o `unauthorized`:** Verifica que el cable USB sea de **datos**, activa **Depuración USB** y acepta el aviso de confianza en Android. Si sigue atascado: `adb kill-server; adb start-server; adb devices`.
- **Error `AccessDeniedException` en Gradle (`android-client\app\build`):** Asegúrate de usar **JDK 17** en `$env:JAVA_HOME`, ejecuta `.\gradlew.bat --stop`, borra `android-client\app\build` y recompila con `.\gradlew.bat :app:assembleDebug --no-daemon`.
- **Un botón `launch_app` no muestra el icono real de la app:** Los iconos de Windows (`appicon_*.png`) se extraen automáticamente cuando `action.kind` es `"launch_app"` y `icon.asset` es `null`. Apunta `action.target` directamente al `.exe` real (no a un acceso directo `.lnk`).
