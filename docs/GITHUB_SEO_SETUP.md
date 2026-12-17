# GitHub Repository SEO & Launch Checklist — `omarbercor/NWD-OpenTouchBar`

Configuración recomendada para posicionar [github.com/omarbercor/NWD-OpenTouchBar](https://github.com/omarbercor/NWD-OpenTouchBar) como proyecto open source en búsquedas de GitHub, Google y Reddit/Hacker News.

---

## 1. Configuración de la sección **About** (arriba a la derecha en GitHub)

### Description (exactamente optimizada para SEO, < 160 caracteres)
```text
Turn any old Android tablet (4.4+) into an open-source USB Touch Bar, Stream Deck alternative, macro pad & emergency touchpad/keyboard for Windows.
```

### Website
```text
https://github.com/omarbercor/NWD-OpenTouchBar/releases
```

### Topics (hasta 20 etiquetas clave en GitHub)
Copia y pega estas etiquetas en *Settings / About -> Topics*:

```text
opentouchbar
stream-deck
streamdeck-alternative
macro-pad
android-tablet
e-waste
no-waste-devices
touchbar
windows-automation
rust
android-java
react
typescript
adb
remote-touchpad
system-monitor
hotkey
gamers
productivity
apache-2
```

---

## 2. Social Preview Image (OpenGraph `1280 x 640 px`)

En **Settings -> General -> Social preview -> Upload an image**, sube una imagen horizontal de **`1280 x 640 px`** (PNG/JPG) con:
- Fondo oscuro `#111214` (estilo *Calm-Tech*).
- Logo NWD: OpenTouchBar (grid 2x3 `#EF4035`) + título grande **NWD: OpenTouchBar**.
- Subtítulo limpio: *"Repurpose old Android 4.4+ tablets into a Windows Touch Bar, Macro Deck & Touchpad"*.
- Una foto o captura real de la tablet ejecutando la barra junto al monitor de PC.

---

## 3. Notas listas para publicar el Release `v0.0.01-beta` en GitHub

En **Releases -> Draft a new release** (`Tag: v0.0.01-beta`), adjunta `NWD-OpenTouchBar-v0.0.01-beta-win64.zip` y usa esta plantilla:

```markdown
## NWD: OpenTouchBar `v0.0.01-beta` (Windows + Android 4.4+)

Turn any old Android tablet or phone (**Android 4.4 KitKat / API 19+**) into a zero-cloud, low-latency USB Touch Bar, Stream Deck alternative, system monitor, and emergency touchpad/keyboard for Windows 10/11.

### Quick Start (No Coding Required)
1. Download and extract **`NWD-OpenTouchBar-v0.0.01-beta-win64.zip`**.
2. Enable **USB Debugging** on your Android tablet and connect a USB data cable.
3. Run **`NWD-OpenTouchBar.exe`** (appears in Windows System Tray), open **Studio** (`http://127.0.0.1:9120`), click **Install APK** (first time), then **Start Tablet**.

### Highlights
- **Auto App Switching + Multi-Page Grids** with swipe memory per app
- **Live Window Tabs** with WASAPI per-app audio indicator, mute tap, and long-press close
- **28 Built-in Presets + 14 Action Types + Real Scan-Code Macros** (plus automatic `.exe` icon & website favicon extraction)
- **Emergency Multitouch Touchpad & Remote Unicode Keyboard** right in the bottom bar
- **Bilingual OpenTouchBar Studio (`EN | ES`)** + downloadable **`ai_profilebuilder.md`** to generate JSON profiles free in Gemini / ChatGPT / Claude
- Licensed under **Apache 2.0**

📖 Full docs: [English](https://github.com/omarbercor/NWD-OpenTouchBar/blob/main/README.md) · [Español](https://github.com/omarbercor/NWD-OpenTouchBar/blob/main/README.es.md)
```
