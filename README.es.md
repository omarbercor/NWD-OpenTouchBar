<div align="center">

🌐 [English](./README.md) | **Español**

# NWD: OpenTouchBar

**Convierte cualquier tablet o teléfono Android antiguo (Android 4.4 KitKat / API 19+) en una TouchBar USB de latencia ultrabaja, alternativa open source a Stream Deck, macro pad, monitor de sistema y touchpad/teclado de emergencia para Windows.**

[![License](https://img.shields.io/badge/Licencia-Apache_2.0-blue.svg)](./LICENSE)
[![Release](https://img.shields.io/badge/Versión-v0.0.01--beta-EF4035.svg)](https://github.com/omarbercor/NWD-OpenTouchBar/releases)
[![Host](https://img.shields.io/badge/PC-Windows_10%2F11-0078D6.svg)](./docs/INSTALLATION.md)
[![Client](https://img.shields.io/badge/Android-4.4%2B_(API_19%2B)-3DDC84.svg)](./docs/INSTALLATION.md)
[![Stack](https://img.shields.io/badge/Stack-Rust_%C2%B7_React_%C2%B7_Java-181A20.svg)](./docs/ARCHITECTURE.md)

*Parte de **No-Waste Devices (NWD)** — proyectos open source para combatir la obsolescencia tecnológica devolviendo a la vida útil dispositivos olvidados en un cajón.*

</div>

---

## ¿Qué hace NWD: OpenTouchBar?

Millones de tablets Android funcionan perfectamente a nivel de pantalla, pero quedan abandonadas porque sus navegadores y tiendas ya son lentos. **NWD: OpenTouchBar** ejecuta un cliente nativo en Java sin dependencias externas compatible desde **Android 4.4 KitKat (API 19)** conectado por USB a un ligero **daemon host en Rust** para Windows 10/11:

- **Cambio automático de perfil por aplicación:** Detecta al instante la ventana activa en Windows (`target_exes`) y cambia tus botones automáticamente entre *Age of Empires IV*, *VS Code*, tu navegador o el escritorio.
- **Cuadrículas multipágina con memoria por app:** Organiza múltiples páginas (`page: 0, 1, 2...`), desliza horizontalmente sobre cualquier zona del grid (`>= 1.5x` ancho de botón para evitar cambios accidentales) y conserva la última página usada en cada aplicación.
- **Tabs de ventanas vivas y control de audio:** Cambia entre ventanas abiertas desde la barra superior, identifica qué app reproduce sonido (WASAPI), silénciala con un toque o ciérrala limpiamente (`WM_CLOSE`) con una pulsación larga.
- **28 Componentes Oficiales + 14 Tipos de Acciones + Macros reales:** Atajos simultáneos, macros secuenciales por *scan-codes* para juegos, atajos dirigidos en segundo plano, silencio maestro/mic/por proceso WASAPI, cambio de salida de audio, multimedia, radios Wi-Fi/Bluetooth, rotación de pantallas, marcadores URL (con descarga automática de favicons), botones *Atrás/Adelante* contextuales en navegador, energía y lanzador de apps que **extrae el icono real del `.exe` automáticamente**.
- **Modo Ratón (Touchpad) y Teclado remoto:** Abre un touchpad multitáctil a 60 Hz (movimiento relativo, clic con 1 dedo, doble toque para arrastrar, scroll y clic derecho con 2 dedos, botones físicos sostenibles) o un teclado IME + barra auxiliar PC (`Esc`, `Tab`, modificadores pegajosos `Ctrl`/`Alt`/`Win`/`Shift`, flechas, fila `Fn` con `F1–F12` y texto Unicode `KEYEVENTF_UNICODE`) directo desde la barra inferior.
- **Sincronización inteligente de energía y bloqueo:** Muestra un salvapantallas calmado (wallpaper + candado) al bloquear Windows, iconos de estado al reiniciar/apagar/suspender y apaga la pantalla de la tablet automáticamente al desconectarse o apagarse el PC, despertándola al reconectar.
- **Barra inferior *Calm-Tech*:** Puntos de página, título del medio en reproducción (GSMTC), telemetría CPU / RAM / GPU de ancho fijo (gris normal, amarillo alerta, rojo peligro), estado de enlace USB (`link`/`unlink`) y reloj.
- **OpenTouchBar Studio bilingüe (`EN | ES`):** Editor visual local en `http://127.0.0.1:9120` con **104 iconos Hugeicons Free**, selector visual de aplicaciones instaladas, herencia global de colores/sidebar y constructor asistido por IA.
- **Seguridad local por USB sin nube:** Todo viaja por túnel local `adb reverse tcp:9120` autenticado con token CSPRNG de 256 bits y validación estricta de `Host`/`Origin`.

---

## Anatomía de la interfaz en la tablet

```text
+-----------------------------------------------------------------------------+
| [Firefox (🔊)]  [VS Code (×)]  [Windows Terminal]  [AoE IV]                 | <- Tabs de ventanas
+-------------------------------------------------------+---------------------+
|  +-----------+  +-----------+  +-----------+  +-----+ |  [ Mic ]            |
|  |  Botón 1  |  |  Botón 2  |  |  Botón 3  |  | B4  | |  [ Vol ]            |
|  +-----------+  +-----------+  +-----------+  +-----+ |  [ ||| Vol Maestro] | <- Sidebar global
|  +-----------+  +-----------+  +-----------+  +-----+ |  [ Bloquear ]       |    o por perfil
|  |  Botón 5  |  |  Botón 6  |  |  Botón 7  |  | B8  | |                     |
|  +-----------+  +-----------+  +-----------+  +-----+ |                     |
+-------------------------------------------------------+---------------------+
| • ◦ | ▶ Medio activo | CPU 14% RAM 42% GPU 51°C | 🖱 ⌨ ⚙ | 🔗 | 10:45        | <- Barra inferior
+-----------------------------------------------------------------------------+
```

---

## Inicio rápido para usuarios (sin conocimientos de programación)

**No** necesitas instalar Rust, Node.js ni Android Studio para usar **NWD: OpenTouchBar**:

1. **Descarga la versión portable:** Baja `NWD-OpenTouchBar-v0.0.01-beta-win64.zip` desde [GitHub Releases](https://github.com/omarbercor/NWD-OpenTouchBar/releases) y descomprímelo en una carpeta (por ejemplo `C:\Apps\NWD-OpenTouchBar\`).
2. **Prepara tu tablet Android (solo la primera vez):**
   - Entra en **Ajustes -> Acerca de la tablet** y toca **Número de compilación** 7 veces para activar las **Opciones de desarrollador**.
   - Activa la **Depuración USB**.
   - Conecta la tablet al PC con un **cable USB de datos** (no solo de carga) y acepta el aviso *"¿Permitir depuración USB?"*.
3. **Ejecuta y conecta:**
   - Haz doble clic en **`NWD-OpenTouchBar.exe`** — se iniciará de forma silenciosa en la **bandeja del sistema de Windows** (junto al reloj).
   - Haz clic derecho en el icono -> **Abrir Studio** (o entra a `http://127.0.0.1:9120`), pulsa **Instalar APK** (solo la primera vez) y después **Iniciar Tablet** (también disponible directo en el menú de la bandeja).

> Consulta pasos detallados y solución de problemas en la [Guía de Instalación](./docs/INSTALLATION.md).

---

## Cómo crear tus propios perfiles y acciones de botones

Tienes **tres formas** de personalizar perfiles y macros para tus juegos, navegadores o herramientas de trabajo:

### 1. Visualmente en OpenTouchBar Studio (`ES` / `EN`)
Abre **`http://127.0.0.1:9120`**, cambia el idioma cuando quieras con **`EN | ES`** en la barra superior y:
- Pulsa **+ Nuevo** en la barra izquierda -> elige la app con **Buscar App / .exe** (escanea programas instalados y ventanas abiertas en Windows sin tener que adivinar nombres `.exe`).
- Toca cualquier casilla en la vista previa de la tablet -> elige entre **28 Componentes Oficiales (Presets)** o cualquiera de los **14 Tipos de Acción** (*Atajo de teclado*, *Macro scan-codes*, *Atajo dirigido*, *Abrir app*, *Abrir carpeta*, *Abrir URL*, *Audio / Salida*, *Multimedia*, *Proyectar*, *Wi-Fi/Bluetooth*, *Sistema Windows*, *Energía*, *Comando*).
- Usa **Grabar atajo** para capturar combinaciones como `Ctrl + Shift + S` o crear secuencias de macros por pasos.
- Arrastra y suelta botones para reordenarlos, añade páginas con **+ Añadir página** y pulsa **Guardar en Tablet**.

### 2. Generando perfiles gratis con tu chat de IA favorito (sin API keys)
1. En OpenTouchBar Studio haz clic en **Importar** -> **Descargar `ai_profilebuilder.md`** (o **Copiar Prompt**).
2. Adjunta [`docs/ai_profilebuilder.md`](./docs/ai_profilebuilder.md) en **Gemini**, **ChatGPT** o **Claude**, rellena el bloque final con tu app y los botones que necesitas, y copia el JSON generado.
3. Pega el JSON en el importador de Studio: validará automáticamente campos, presets e iconos antes de sincronizarlo a tu tablet.

### 3. Editando JSON manualmente
Consulta ejemplos listos para copiar en [`docs/ACTIONS_JSON_GUIDE.md`](./docs/ACTIONS_JSON_GUIDE.md) y la referencia completa de campos en [`docs/PROFILE_SCHEMA.md`](./docs/PROFILE_SCHEMA.md).

---

## Para desarrolladores (compilar desde código fuente y arquitectura)

```text
NWD-OpenTouchBar/
├── daemon/          # Daemon host en Rust (Axum HTTP/WS, Win32 SendInput, WASAPI, GSMTC, NVML, UIA, Tray)
├── web-studio/      # OpenTouchBar Studio (React 19, TypeScript, Vite 6, Tailwind v4, Hugeicons, i18n EN/ES)
├── android-client/  # Cliente Java nativo (Android API 19+, cero dependencias, cliente RFC 6455 propio)
├── profiles/        # Perfiles iniciales (default, browser, vscode, aoe4)
├── scripts/         # Empaquetado (package-release.ps1), generador Hugeicons Android, verificador <=200 líneas
└── docs/            # Arquitectura, PRD, Esquema, Guía de Acciones, Instalación (ES/EN), Roadmap
```

### Comandos rápidos de compilación (PowerShell)
```powershell
git clone https://github.com/omarbercor/NWD-OpenTouchBar.git
cd NWD-OpenTouchBar

# 1. Compilar Web Studio y correr pruebas del daemon Rust
cd web-studio; npm install; npm run build; cd ..
cargo test -p phoenixdeck-daemon

# 2. Compilar e instalar APK Android (requiere JDK 17)
$env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot"
cd android-client; .\gradlew.bat testDebugUnitTest :app:assembleDebug; cd ..

# 3. Arrancar todo el entorno de desarrollo
.\start-opentouchbar.ps1 -OpenStudio
```

Todo el código sigue la regla modular de **`<= 200` líneas por archivo** (`node scripts/check-line-limits.mjs`). Lee [`CONTRIBUTING.es.md`](./CONTRIBUTING.es.md) y [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) antes de abrir un Pull Request.

---

## Funcionalidades futuras (Roadmap)

Próximos hitos planeados después de la beta (lista completa en [`docs/ROADMAP.md`](./docs/ROADMAP.md)):

- **Modo inalámbrico (Wi-Fi LAN + QR y Bluetooth RFCOMM):** Usar la tablet sin cable USB desde cualquier lugar de la habitación escaneando un QR en Studio.
- **Plantillas de Sidebars reutilizables:** Crear barras laterales con nombre (p. ej. *"Sidebar Juegos"*, *"Sidebar Edición"*) y asignarlas a grupos de aplicaciones.
- **Modo "Editando en vivo" (*Live Edit Preview*):** Indicador visual en la tablet cuando Studio está abierto mostrando cada cambio en tiempo real.
- **Slider de volumen por aplicación y Play/Pausa táctil en barra inferior:** Ajustar el volumen WASAPI de la app activa desde el sidebar y pausar/reanudar tocando el título del medio en reproducción.
- **Selector visual de `.exe` en `launch_app` y duplicación de perfiles:** Elegir programas instalados al crear botones de apertura y clonar perfiles o copiar botones entre páginas.
- **Mantener PC despierto (*Caffeine*) y brillo por perfil:** Evitar la suspensión/bloqueo desde un botón y personalizar brillo y salvapantallas (*reloj Braun*, *galería*, *negro*) por aplicación.
- **Servidor MCP (`opentouchbar-mcp`):** Permitir que asistentes IA locales (Claude Desktop, Cursor, Gemini CLI, etc.) consulten acciones y creen perfiles directo sobre la API local.
- **Paquetes de temas comunitarios (`.otbpack`), instalador tradicional de Windows (`.msi`/`Setup.exe`) y soporte multi-tablet.**

---

## Índice de documentación

| Documento | Público | Descripción |
| :--- | :--- | :--- |
| [Guía de Instalación (ES)](./docs/INSTALLATION.md) · [(EN)](./docs/INSTALLATION.en.md) | Todos | Arranque portable rápido, compilación desde fuente, `start-opentouchbar.ps1` y solución de fallos. |
| [Constructor IA (`ai_profilebuilder.md`)](./docs/ai_profilebuilder.md) | Usuarios | Prompt y especificación lista para adjuntar a un chat de IA y generar perfiles JSON válidos. |
| [Guía de Acciones JSON](./docs/ACTIONS_JSON_GUIDE.md) | Usuarios avanzados | Ejemplos listos para copiar de los 14 tipos de acciones, macros y nombres de teclas. |
| [Esquema de Perfiles y Temas](./docs/PROFILE_SCHEMA.md) | Avanzados / Devs | Referencia campo por campo de perfiles, temas, sidebars, configuración global y 104 iconos. |
| [Arquitectura Técnica](./docs/ARCHITECTURE.md) | Desarrolladores | Diseño en 3 capas, endpoints `/api/v1/*`, protocolo WebSocket `/ws` y modelo de seguridad. |
| [Roadmap y Backlog](./docs/ROADMAP.md) | Todos | Tareas completadas, mejoras futuras y restricciones nativas de Windows. |
| [Contribuir (ES)](./CONTRIBUTING.es.md) · [(EN)](./CONTRIBUTING.md) | Colaboradores | Regla `<= 200` líneas, tests, cómo añadir iconos/acciones e higiene de PRs. |
| [Changelog](./CHANGELOG.md) | Todos | Notas de lanzamiento de `v0.0.01-beta` y limitaciones conocidas. |

---

## Preguntas frecuentes y limitaciones conocidas

- **¿Requiere internet o cuentas en la nube?** No. Todo corre 100% local entre tu PC y tu tablet por USB.
- **¿Por qué aparece `no devices found`?** Muchos cables USB solo sirven para cargar. Prueba con un **cable USB de datos**, activa la **Depuración USB** y acepta la huella RSA en la tablet.
- **¿El Touchpad/Teclado remoto puede desbloquear el PIN de Windows o pulsar ventanas UAC?** Windows aísla intencionalmente el *Secure Desktop* (pantalla de bloqueo / diálogos UAC elevados) frente a `SendInput` en modo usuario. Una vez desbloqueado el escritorio, funciona con normalidad.

---

## Licencia

Distribuido bajo la **Licencia Apache, Versión 2.0** — consulta [LICENSE](./LICENSE) para más detalles.
Repositorio oficial: [https://github.com/omarbercor/NWD-OpenTouchBar](https://github.com/omarbercor/NWD-OpenTouchBar)
