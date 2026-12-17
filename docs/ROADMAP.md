# NWD: OpenTouchBar Roadmap & Feature Backlog

Hoja de ruta viva del proyecto **NWD: OpenTouchBar** (*No-Waste Devices*). Para especificaciones técnicas y protocolos, consulta [`ARCHITECTURE.md`](./ARCHITECTURE.md) y [`PRD.md`](./PRD.md).

---

## Completado (`v0.0.01-beta`)

### Daemon Host Windows (`daemon/` — Rust)
- Servidor loopback (`127.0.0.1:9120`) HTTP + WebSocket con token CSPRNG y validación estricta de `Host` / `Origin`.
- **Aplicación standalone con System Tray (`NWD-OpenTouchBar.exe`):** arranque sin consola en Release, instancia única, menú en bandeja (*Abrir Studio*, *Iniciar Tablet USB*, *Instalar APK*, *Iniciar con Windows*, *Salir*) y puente USB `adb reverse` automático en segundo plano.
- **Puente USB integrado:** endpoints `POST /api/v1/tablet/connect` e `install-apk` usando `adb.exe` empaquetado.
- Detección automática de perfil por `.exe`, lista de ventanas abiertas con detección de audio WASAPI, silencio por app (`TOGGLE_APP_MUTE`) y cierre respetuoso (`WM_CLOSE`).
- **28 Componentes Oficiales (`preset`) + 14 `ActionConfig`:** atajos, macros por scan-codes, atajos dirigidos, audio/salida de audio, media, display, `launch_app` (con extracción automática de icono `.exe` y apps nativas Windows), `explorer`, `radio` (Wi-Fi/Bluetooth), `open_url` (con extracción de favicon en la primera visita), `system` (incluyendo `browser_back`, `browser_forward`, `browser_incognito`), `power` y `command`.
- **Entrada remota Touchpad + Teclado (`MOUSE_MOVE`, `MOUSE_BUTTON`, `MOUSE_SCROLL`, `TEXT_INPUT`, `KEY_INPUT`):** inyección Win32 `SendInput` de movimiento relativo, clics izquierdo/derecho/medio con arrastre sostenido, scroll horizontal/vertical, teclado Unicode (`KEYEVENTF_UNICODE` independiente de la distribución de Windows) y combinaciones con modificadores.
- Sincronización de wallpaper Windows, telemetría en vivo (`CPU / RAM / GPU` con umbrales `warn`/`danger`), estado multimedia global (GSMTC), herencia dinámica de color global (`inherit_global_accent`) y sincronización de energía/sesión/monitor Windows (`WM_WTSSESSION_CHANGE`, `WM_POWERBROADCAST` + `GUID_CONSOLE_DISPLAY_STATE`, `WM_ENDSESSION`).

### OpenTouchBar Studio (`web-studio/` — React + TypeScript)
- Editor visual con pestañas separadas (*Perfil*, *Botón*, *Global*), cuadrículas multipágina, selector de **Built-in Component (Preset)**, auto-icono/etiqueta por acción, opción **Global** para heredar el color de realce por perfil, importador/validador JSON con descarga directa de [`ai_profilebuilder.md`](./ai_profilebuilder.md), y botones **Iniciar Tablet** / **Instalar APK**.

### Cliente Android nativo (`android-client/` — Java API 19+)
- Cero dependencias externas (`com.nwd.opentouchbar`, compatible desde Android 4.4 KitKat).
- **104 iconos vectoriales Hugeicons Free** compilados como `VectorDrawable` nativos (`ic_lucide_*`, conservando claves retrocompatibles).
- **Vibración háptica táctil (`Haptics`):** respuesta táctil ligera al pulsar botones, cambiar de página por swipe y tocar tabs, más vibración de confirmación en pulsación larga para cerrar apps.
- **Modo Ratón (Touchpad) y Teclado de emergencia / remoto:** accesos directos de ratón y teclado junto a ajustes en la barra inferior; touchpad multitáctil con aceleración y coalescing a ~60 Hz (clic 1 dedo, clic derecho 2 dedos, scroll 2 dedos, doble toque para arrastrar y botones físicos con arrastre sostenido) y puente IME nativo + barra auxiliar PC (`Esc`, `Tab`, modificadores pegajosos `Ctrl`/`Alt`/`Win`/`Shift`, `Supr`, flechas y fila `Fn` con `F1–F12`, `Home`, `End`, `PgUp`, `PgDn`, `Ins`, `PrtSc`).
- Tabs de ventanas vivas con indicador/mute de audio, cierre largo y color de realce dinámico (Global o por app), grid multipágina con swipe `1.5x` y memoria por perfil, sidebar con herencia global, barra inferior *calm-tech* (puntos de página, medio activo, telemetría de ancho fijo, ajustes, icono `link`/`unlink` y reloj), y modo reposo/pantalla inteligente (screensaver atenuado con wallpaper + candado al bloquear Windows y oscurecimiento/blackout al apagar monitor, suspender, apagar o desconectar).

### Distribución portable
- Empaquetado 1-clic (`scripts/package-release.ps1`) generando `NWD-OpenTouchBar-v0.0.01-beta-win64.zip` con `NWD-OpenTouchBar.exe`, `NWD-OpenTouchBar-v0.0.01-beta.apk`, `adb.exe`, perfiles iniciales limpios y documentación.

---

## Próximas tareas (Backlog Post-Beta `v0.0.01`)

### 1. Bugs y correcciones rápidas
- ~~**Conservar página activa al guardar en Studio:**~~ *(Corregido en `useProfileDraft.ts`: ya mantiene `activePage` al guardar sin regresar a Página 1).*
- **Icono del botón `PLAY / PAUSE` en Windows:** revisar el mapeo/renderizado del botón `PLAY / PAUSE` (p. ej. `PlayIcon` vs `PlaySquareIcon` y `icon_override` al pausar) para asegurar un icono inequívoco de Play/Pausa y que nunca muestre un icono incorrecto (como micrófono).
- **Pantalla de la tablet queda encendida al apagar el PC:** ~~*(Corregido: heartbeat WebSocket de 4 s en el daemon + `soTimeout` de 10 s en `Rfc6455WebSocketClient`, `DISCONNECT_BLACKOUT_DELAY_MS` reducido a 4 s, y despertador `KEYCODE_WAKEUP` + relanzamiento USB automático en `run_usb_bridge_watcher` cuando vuelve a arrancar Windows).*~~

### 2. Mejoras de UX en OpenTouchBar Studio (Dashboard web)
- **Selector / explorador de apps en la acción `launch_app`:** agregar botón "Examinar..." y lista de programas instalados directamente dentro del campo de `launch_app` para elegir el `.exe` sin tener que saber su nombre de archivo.
- **Plantillas de Sidebars reutilizables (*Sidebar Presets*):** permitir crear y nombrar múltiples sidebars (p. ej. `"Sidebar Juegos"`, `"Sidebar Trabajo"`) y asignarlos fácilmente a grupos de aplicaciones sin configurarlos uno por uno.
- **Duplicar perfiles y mover/copiar botones entre páginas:** clonar perfiles existentes y enviar/copiar botones a otra página del mismo perfil desde Studio sin recrearlos desde cero.
- **Modo "Editando en vivo" (*Live Edit Preview*):** detectar cuando el navegador está abierto en Studio (`http://127.0.0.1:9120/`), reflejar los cambios en tiempo real sobre la tablet y mostrar un indicador visual en toda la app (p. ej. borde rojo sutil con efecto de respiración).

### 3. Mejoras de UX y controles en TouchBar (Tablet & Windows)
- **Fijar perfil manualmente (*Pin / Lock Profile*):** botón/icono de pin en la barra inferior de la tablet para mantener fijado el perfil actual temporalmente al hacer Alt+Tab rápido a otra ventana.
- **Slider de volumen por aplicación activa en el Sidebar:** controlar directamente desde la barra derecha el volumen WASAPI de la aplicación activa (además del volumen maestro).
- **Bottom bar — Toggle Play/Pausa en el medio activo:** hacer táctil la zona del título en reproducción (`BottomBarMediaSlot`) para alternar Play/Pausa con un toque directo sin ocupar un botón del grid.
- ~~**Botón Proyectar (`display`) en modo `cycle` directo (estilo `audio_output`):**~~ *(Implementado: `display.mode = "cycle"` con `modes` opcionales para ciclar directo con `DisplaySwitch.exe` entre `extend` / `internal` / `external` / `clone`, actualizado en el preset `win_display_project`, catálogo y chips de Studio).*
- ~~**Navegador — `Back` / `Forward` contextual:**~~ *(Implementado: detección vía Windows UI Automation en Firefox/Edge/Chrome/Brave/Opera/Vivaldi/Arc usando el nuevo estado inactivo universal `ItemVisualState::Disabled` cuando no hay historial anterior o siguiente).*
- **Confirmación de acciones destructivas (`power`):** requerir pulsación larga o confirmación en la tablet para `restart` y `shutdown`.
- **Botón anclado al inicio de la barra de tabs (Desktop por defecto, solo icono):** añadir un botón fijo (solo icono, sin texto) al inicio de `TopTabsBarView` que por defecto muestre el escritorio (`show_desktop`), pero pueda configurarse en Studio para cambiar su acción/icono u ocultarlo.
- **Edición de botones y settings desde la app Android *(a discusión)*:** evaluar una UX táctil para editar acciones y ajustes directamente desde la tablet sin abrir Studio en el navegador.
- ~~**Modo Ratón (Touchpad) y Teclado de emergencia / remoto:**~~ *(Implementado: accesos rápidos de **Ratón** y **Teclado** en la barra inferior junto a ajustes con overlay de Touchpad multitáctil a ~60 Hz + botones físicos izquierdo/derecho sostenibles y overlay de Teclado con IME Unicode + barra auxiliar PC de modificadores pegajosos y teclas `Fn`; quedan solo las limitaciones inherentes de Windows para ventanas elevadas UAC y Secure Desktop).*
- **No bloquear el PC (*Keep Awake / Caffeine*):** acción/toggle configurable (en el grid o barra inferior) que mantenga activo Windows evitando el bloqueo automático y la suspensión mediante micro-movimientos periódicos imperceptibles de ratón (o `SetThreadExecutionState`), ideal para descargas, compilaciones o presentaciones.

### 4. Conectividad inalámbrica (Wi-Fi / Bluetooth + QR)
- **Conexión sin cable USB (Wi-Fi LAN + QR / Bluetooth):** analizar transporte opcional por **Wi-Fi LAN** con emparejamiento mediante **código QR** en OpenTouchBar Studio escaneado desde la tablet, y evaluar viabilidad técnica de **Bluetooth RFCOMM** en Android API 19+ para usar la TouchBar sin cable USB.

### 5. Energía y pantalla inteligente (PC ↔ Tablet)
- ~~**Atenuar / apagar pantalla al bloquear o apagar el PC y despertar al reconectar:**~~ *(Implementado: el daemon detecta `WM_WTSSESSION_CHANGE`, `WM_POWERBROADCAST` + `GUID_CONSOLE_DISPLAY_STATE` y `WM_ENDSESSION`; muestra screensaver atenuado con wallpaper + candado al bloquear, pantallas solo con icono temporal para reiniciar/apagar/suspender/hibernar, y blackout automático al finalizar o cortar conexión).*
- **Modos avanzados de Screensaver al bloquear PC:** añadir selector en Studio para elegir entre *Wallpaper + candado* (actual), *Reloj minimalista (Braun)*, *Galería de imágenes* o *Pantalla negra*, además de brillo personalizable en modo bloqueo.
- **Control de brillo de pantalla Global y por perfil de aplicación:** añadir en Settings Globales (`GlobalDefaults`) un nivel de brillo por defecto (*Sistema / Auto* o `5%–100%`) y en cada perfil (`ThemeConfig`) la opción **Global** o brillo personalizado (p. ej., brillo alto en apps de trabajo de día y brillo bajo en juegos nocturnos para no distraer), manteniendo siempre la prioridad de los estados `locked` y `blackout`.
- **Ciclo completo al apagar y volver a encender el PC *(pendiente de verificar, discutir y documentar)*:** validar qué ocurre cuando el PC se apaga por completo y pasa tiempo apagado (si la app Android sigue abierta con la pantalla apagada o si Android la cierra/suspende, si el bloqueo de la tablet interfiere y cómo se despierta/reabre automáticamente al encender el PC mediante inicio con Windows + puente USB `adb reverse` + `am start` / `WAKE_LOCK`) y documentar el comportamiento y configuración recomendada.
- **Despertar el PC al tocar la tablet *(idea futura)*:** cuando el PC tenga solo el monitor apagado (`display_off`) o esté bloqueado (`locked`), permitir que un toque en la tablet envíe una señal al daemon para mover imperceptiblemente el ratón / emitir `ES_DISPLAY_REQUIRED` y encender el monitor del PC al instante *(para PC suspendido S3 o apagado no es posible por ADB USB estándar, pero al habilitar Wi-Fi LAN se podría evaluar Wake-on-LAN)*.

### 6. Instalador tradicional de Windows y firma de release
- **Instalador Windows (`Setup.exe` / `.msi`):** empaquetado con Inno Setup o WiX (instalación en `Program Files` / `%LOCALAPPDATA%\Programs`, accesos directos, desinstalador y arranque con Windows).
- **Icono `.ico` embebido en `NWD-OpenTouchBar.exe`** (visible en Explorador y barra de tareas) y opción de embeber `studio/` en el binario (`rust-embed`).
- **Keystore de firma propia para APK Android** en builds `release`.

### 7. Integración IA (MCP) y arquitectura futura
- **Servidor MCP (`opentouchbar-mcp`):** exponer catálogo de acciones, `preset` oficiales, apps instaladas y validación/creación directa de perfiles vía `http://127.0.0.1:9120/api/v1/*` sin copiar JSON manualmente.
- **Integración completa de Themes y documentación:** aplicar dinámicamente `theme.font_style` en Android, soportar paquetes de temas instalables (*Theme Packs*) y portables `.otbpack` (perfil + imágenes), y crear documentación dedicada (`docs/THEMES_GUIDE.md` y esquema JSON) para que cualquier usuario pueda diseñar sus propios temas.
- **Multi-tablet:** sincronizar varias tablets simultáneamente desde un mismo PC.
- **Limpieza interna de nombres:** unificar identificadores internos heredados (`phoenixdeck` → `opentouchbar`).

---

## Restricciones conocidas del sistema operativo
- **Desbloqueo por PIN de Windows (No viable):** Windows aísla la pantalla de inicio de sesión en el *Secure Desktop* (`Winlogon`), bloqueando intencionalmente la inyección `SendInput` desde procesos de sesión de usuario.
