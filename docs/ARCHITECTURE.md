# Arquitectura y Referencia Técnica — NWD: OpenTouchBar (`v0.0.01-beta`)

Este documento describe el diseño interno, los protocolos de comunicación, la seguridad y las convenciones de código de **NWD: OpenTouchBar** para que cualquier desarrollador pueda mantener o extender el proyecto.

---

## 1. Arquitectura de 3 capas

```mermaid
flowchart LR
    Tablet["Cliente Android (API 19+)\nJava puro, sin dependencias externas"]
    ADB["Túnel USB ADB Reverse\n127.0.0.1:9120"]
    Daemon["Daemon Windows (Rust + Axum)\nWin32 / WASAPI / GSMTC / NVML+PDH"]
    Studio["OpenTouchBar Studio\nReact 19 + TypeScript + Tailwind v4"]

    Tablet <-->|"WebSocket /ws + HTTP Assets"| ADB
    ADB <-->|"Loopback TCP"| Daemon
    Studio <-->|"REST /api/v1/* + SPA"| Daemon
```

1. **Daemon Windows (`daemon/` — Rust):** núcleo del sistema. Detecta la ventana activa cada `poll_interval_ms` (350 ms por defecto), cambia el perfil activo, enumera ventanas abiertas y sesiones de audio WASAPI, captura estado multimedia (GSMTC), lee telemetría (CPU, RAM, GPU), ejecuta acciones Win32 y sirve tanto el WebSocket de la tablet como la API REST + SPA de Studio en `127.0.0.1:9120`.
2. **OpenTouchBar Studio (`web-studio/` — React 19 + Vite):** interfaz visual servida localmente desde `http://127.0.0.1:9120` para diseñar perfiles multipágina, elegir cualquiera de los 103 iconos Lucide, configurar colores/fondos, ajustar umbrales de telemetría y editar el sidebar global.
3. **Cliente Android (`android-client/` — Java puro, minSdk 19):** aplicación ligera sin dependencias externas (compatible con Android 4.4 KitKat en adelante) para reciclar tablets antiguas. Renderiza tabs de ventanas, cuadrícula multipágina con swipe horizontal (`>= 1.5x` ancho de botón), sidebar derecho y barra inferior calm-tech.

> **Nota sobre identificadores internos en Beta `0.0.01`:** el nombre oficial del producto es **NWD: OpenTouchBar** y el `applicationId` de Android es `com.nwd.opentouchbar`. Durante esta beta, los nombres internos del crate (`phoenixdeck-daemon`), la carpeta de configuración (`%APPDATA%\PhoenixDeck\config.json`) y el paquete Java (`com.phoenixdeck.client`) mantienen su identificador original por compatibilidad.

---

## 2. Estructura del repositorio

```text
PhoenixDeck/
├── daemon/                  # Daemon backend en Rust (crate phoenixdeck-daemon)
│   ├── src/
│   │   ├── actions/         # Ejecutores Win32, SendInput, WASAPI, radio, sistema, estado vivo
│   │   ├── api/             # Endpoints REST (/api/v1/*) y catálogo de acciones
│   │   ├── assets/          # Caché de fondos, wallpaper de Windows e iconos extraídos de .exe
│   │   ├── config/          # AppConfig, ProfileStore, herencia de sidebar global
│   │   ├── core/            # Modelos JSON (Profile, ActionConfig, Settings) y protocolo WS
│   │   ├── telemetry/       # Proveedores CPU, RAM, GPU (NVML/PDH/WMI) y evaluador de niveles
│   │   ├── transport/       # Servidor Axum, seguridad Host/Origin/Bearer, handlers WS y HTTP
│   │   └── watcher/         # Sondeo de ventana activa y lista de ventanas abiertas + audio
│   └── tests/               # Pruebas de integración del transporte y protocolo
├── web-studio/              # Editor visual OpenTouchBar Studio (React 19 + TS + Tailwind v4)
│   └── src/
│       ├── components/      # Canvas del deck, paginador de páginas, tabs de ajustes, selectores
│       ├── icons/           # Catálogo de 103 iconos Lucide (catalogCore.ts + catalogExtended.ts)
│       ├── hooks/           # Estado de Studio y persistencia con el daemon
│       └── api/             # Cliente HTTP tipado hacia /api/v1/*
├── android-client/          # App Android nativa (minSdk 19 / compileSdk 33, Java puro)
│   └── app/src/main/
│       ├── java/com/phoenixdeck/client/
│       │   ├── net/         # Cliente WebSocket RFC 6455 propio + cargador HTTP de assets
│       │   ├── model/       # Modelos y parsers JSON (org.json)
│       │   └── ui/          # Vistas custom (SquircleDrawable, Tabs, SwipeGrid, Sidebar, BottomBar)
│       └── res/drawable/    # VectorDrawables Lucide generados + recursos de UI
├── profiles/                # Perfiles JSON activos y carpeta profiles/assets/
├── scripts/                 # Utilidades de mantenimiento (límites de líneas y generación Lucide)
├── docs/                    # Documentación técnica, esquema JSON y guías
├── start-opentouchbar.ps1   # Script unificado de arranque en Windows PowerShell
└── start-opentouchbar.cmd   # Lanzador rápido para doble clic / CMD
```

---

## 3. Referencia de API REST (`http://127.0.0.1:9120`)

Todos los endpoints protegidos requieren la cabecera `Authorization: Bearer <pairing_token>`. Cuando abres Studio en el navegador desde `http://127.0.0.1:9120`, el servidor inyecta `<meta name="opentouchbar-token">` en el HTML de forma automática.

| Método y Ruta | Auth | Descripción |
| :--- | :---: | :--- |
| `GET /api/v1/health` | Pública | Estado del daemon (`status`, versión y resumen básico). |
| `GET /api/v1/profiles` | Bearer | Lista todos los perfiles cargados desde `profiles/*.json`. |
| `POST /api/v1/profiles` | Bearer | Crea un nuevo perfil validando ID y dimensiones de grid. |
| `GET /api/v1/profiles/{id}` | Bearer | Devuelve el perfil solicitado. |
| `PUT /api/v1/profiles/{id}` | Bearer | Actualiza y persiste en disco el perfil `{id}`. |
| `DELETE /api/v1/profiles/{id}` | Bearer | Elimina un perfil (el perfil `default` está protegido). |
| `GET /api/v1/actions/catalog` | Bearer | Catálogo descriptivo de acciones y grupos de teclas soportados. |
| `GET /api/v1/ai-prompt` | Bearer | Devuelve el archivo guía (`docs/ai_profilebuilder.md`) para generar perfiles con cualquier chat de IA. |
| `POST /api/v1/tablet/connect` | Bearer | Crea túnel `adb reverse` y lanza `NWD: OpenTouchBar` en la tablet USB con su token. |
| `POST /api/v1/tablet/install-apk` | Bearer | Instala el APK incluido en la tablet conectada por USB (`adb install -r`) y la inicia emparejada. |
| `GET /api/v1/audio/outputs` | Bearer | Dispositivos de reproducción de audio activos en Windows. |
| `GET /api/v1/settings/telemetry` | Bearer | Lee los umbrales `{ warn, danger }` actuales de telemetría. |
| `PUT /api/v1/settings/telemetry` | Bearer | Actualiza y persiste los umbrales en `config.json`. |
| `GET /api/v1/settings/global` | Bearer | Lee `global_defaults` (tema base y `default_sidebar`). |
| `PUT /api/v1/settings/global` | Bearer | Guarda `global_defaults` en `config.json` y refresca perfiles conectados. |
| `POST /api/v1/settings/global/apply-theme` | Bearer | Aplica `global_defaults` visuales en lote a los perfiles seleccionados. |
| `GET /api/v1/apps/installed` | Bearer | Escanea accesos directos instalados / ejecutables detectados en Windows. |
| `POST /api/v1/system/pick-file` | Bearer | Abre el selector nativo de archivos de Windows para elegir `.exe`. |
| `POST /api/v1/system/pick-folder` | Bearer | Abre el selector nativo de carpetas de Windows para `explorer`. |
| `GET /api/v1/devices` | Bearer | Lista tablets conectadas actualmente y su telemetría de batería. |
| `GET /api/v1/processes` | Bearer | Lista procesos en ejecución / ejecutables con ventana en Windows. |
| `GET /api/v1/telemetry` | Bearer | Instantánea actual de métricas CPU / RAM / GPU y niveles (`normal`, `warn`, `danger`). |
| `GET /api/v1/assets` | Bearer | Lista archivos disponibles en `profiles/assets/`. |
| `GET /api/v1/assets/{filename}` | Bearer | Descarga un asset (wallpaper, fondo personalizado o icono). |
| `POST /api/v1/assets/{filename}` | Bearer | Sube un asset (límite máximo de cuerpo: **10 MB**). |
| `GET /*` | — | Fallback SPA que sirve `web-studio/dist` inyectando el token en `<head>`. |

---

## 4. Protocolo WebSocket (`/ws`)

Conexión bidireccional usada por la tablet Android (`PROTOCOL_VERSION = 1`). Tras abrir `/ws`, el cliente debe autenticarse con `HELLO` antes de operar.

### Mensajes Cliente → Servidor (`type`)
| `type` | Campos principales | Descripción |
| :--- | :--- | :--- |
| `HELLO` | `protocol_version`, `token`, `device_id`, `device_model`, `android_sdk`, `screen` | Handshake inicial y autenticación con `pairing_token`. |
| `REQUEST_PROFILE` | `profile_id` | Solicita la definición completa de un perfil. |
| `TRIGGER_ACTION` | `profile_id`, `item_id`, `event` (`"tap" \| "down" \| "up"`) | Ejecuta o pulsa la acción de un botón en el PC. |
| `SET_VALUE` | `profile_id`, `item_id`, `value` (`f32`) | Actualiza el valor de un slider (ej. volumen maestro `0..100`). |
| `FOCUS_WINDOW` | `hwnd` (`u64`) | Lleva al frente la ventana de Windows seleccionada en las tabs. |
| `CLOSE_WINDOW` | `hwnd` (`u64`) | Envía `WM_CLOSE` respetuoso a la ventana (respeta diálogos de confirmación). |
| `TOGGLE_APP_MUTE` | `exe_name` | Silencia o reactiva el audio WASAPI del proceso asociado al tab. |
| `DEVICE_STATUS` | `battery_pct`, `battery_temp_c`, `is_charging` | Reporta estado de batería de la tablet al daemon. |

### Mensajes Servidor → Cliente (`type`)
| `type` | Campos principales | Descripción |
| :--- | :--- | :--- |
| `HELLO_ACK` | `protocol_version`, `device_id` | Confirmación de emparejamiento aceptado. |
| `ERROR` | `code`, `message` | Notificación de error de protocolo, validación o autenticación. |
| `SYNC_MANIFEST` | `profiles[]`, `assets[]` | Inventario con hashes SHA-256 para sincronización incremental. |
| `PROFILE_DATA` | `profile` | Perfil completo resuelto (con `sidebar` global aplicado si `inherit_global_sidebar` es `true`). |
| `SWITCH_PROFILE` | `profile_id`, `profile_name`, `active_exe`, `window_title` | Ordena cambiar la UI al perfil asociado a la app activa. |
| `ACTION_ACK` | `item_id`, `ok` | Resultado de la ejecución de un botón. |
| `TELEMETRY` | `metrics`, `levels` | Métricas CPU/RAM/GPU y severidad (`normal`, `warn`, `danger`). |
| `SYSTEM_STATE` | `master_volume_pct`, `master_muted`, `mic_muted` | Estado actual del audio del sistema. |
| `OPEN_WINDOWS` | `windows[]` | Lista de ventanas abiertas (`hwnd`, `exe_name`, `title`, `is_active`, `has_audio`, `audio_muted`, `icon_asset`). |
| `ITEM_STATES` | `states` | Mapa por `item_id` con `state` (`normal`, `subtle_active`, `active`, `danger`), `subtitle` e `icon_override`. |
| `POWER_STATE` | `state`, `idle_mode` | Estado de energía / modo reposo del host. |
| `MEDIA_STATE` | `title`, `artist`, `playing` | Medio actualmente en reproducción detectado vía Windows GSMTC. |

---

## 5. Modelo de seguridad

- **Solo loopback (`127.0.0.1:9120`):** el daemon no escucha en interfaces LAN ni Wi-Fi externas. La tablet se comunica por túnel USB (`adb reverse tcp:9120 tcp:9120`).
- **Validación estricta de `Host` y `Origin`:** middleware en Axum bloquea peticiones de orígenes externos (protección contra CSRF y DNS rebinding).
- **Token Bearer de 256 bits:** generado mediante CSPRNG del sistema y comparado en tiempo constante (`constant_time_eq`).
- **Bloqueo de `command` arbitrario en UI:** las acciones de tipo `command` existen únicamente por edición manual de JSON en disco y están restringidas en OpenTouchBar Studio.
- **Cierre seguro de ventanas:** los tabs utilizan `PostMessageW(..., WM_CLOSE, ...)` para que aplicaciones con documentos sin guardar puedan pedir confirmación al usuario sin pérdida de datos.

---

## 6. Reglas de código y modularidad

1. **Límite estricto de 200 líneas por archivo fuente:** todos los archivos `.rs`, `.java`, `.ts`, `.tsx`, `.mjs` y `.js` del proyecto deben mantenerse en `<= 200` líneas para preservar separación de responsabilidades. Se verifica automáticamente con:
   ```powershell
   node scripts/check-line-limits.mjs
   ```
2. **Cero dependencias externas en Android:** `android-client` usa únicamente APIs estándar del SDK Android para mantener compatibilidad real con **API 19 (Android 4.4 KitKat)** y APKs mínimos.
3. **Generación de iconos vectoriales:** al agregar iconos en `web-studio/src/icons/`, ejecuta `node scripts/generate-android-lucide-icons.mjs` para generar automáticamente los `VectorDrawable` XML y actualizar `LucideIconRegistry.java`.
