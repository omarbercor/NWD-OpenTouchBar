# Guía de Acciones JSON — NWD: OpenTouchBar

Los perfiles se guardan en `profiles/<id>.json`. Puedes editarlos en **OpenTouchBar Studio** (`http://127.0.0.1:9120`) o generar archivos JSON propios directamente siguiendo esta referencia.

> **¿Buscas qué valores aceptan `theme`, `background_mode`, `corner_shape`, `font_style`, `sidebar`, `feedback`, `config.json` o las 103 claves de iconos Lucide?** Consulta la referencia completa en [Esquema de Perfiles y Configuración (`PROFILE_SCHEMA.md`)](./PROFILE_SCHEMA.md).

---

## 1. Estructura base de un perfil

```json
{
  "schema_version": 1,
  "id": "mi_perfil",
  "name": "Mi Perfil",
  "target_exe": "MiApp.exe",
  "target_exes": ["MiApp.exe", "MiAppLauncher.exe"],
  "grid": {
    "rows": 2,
    "cols": 4,
    "gap_px": 12
  },
  "inherit_global_sidebar": true,
  "sidebar": null,
  "theme": {
    "background_mode": "desktop_wallpaper",
    "background_color": "#111214",
    "background_asset": null,
    "overlay_opacity": 0.55,
    "accent_color": "#FF5A1F",
    "corner_shape": "squircle",
    "font_style": "monospace"
  },
  "items": []
}
```

### Campos principales de cada botón en `items`

| Campo | Tipo | Descripción |
| :--- | :--- | :--- |
| `id` | `string` | Identificador único dentro del perfil (ej. `"btn_steam"`). |
| `page` | `number` | Página donde vive el botón (`0` = Página 1, `1` = Página 2, ...). Opcional, por defecto `0`. |
| `row`, `col` | `number` | Fila y columna base en el grid (empezando en `0`). |
| `row_span`, `col_span` | `number` | Cuántas celdas ocupa (`1` por defecto). |
| `type` | `"button" \| "slider" \| "telemetry"` | Tipo de elemento. |
| `label` | `string` | Texto del botón. |
| `icon` | `object` | `{ "name": "gamepad", "active_name": null, "asset": null, "show_label": true }`. |
| `action` | `object` | Objeto con `"kind"` y sus parámetros (ver sección 2). |
| `feedback` | `object` | Opcional: `{ "active_state": "none \| subtle \| accent \| danger", "show_subtitle": true \| false }`. |

> **Nota sobre iconos en `launch_app`:** Si usas `"kind": "launch_app"` y dejas `"asset": null`, el daemon extrae automáticamente el icono real del `.exe` en color completo.

---

## 2. Ejemplos de todas las acciones (`action.kind`)

### 2.1 Atajo de teclado (`shortcut`)
Envía cualquier combinación de teclas de forma simultánea.

```json
{
  "id": "btn_copy_terminal",
  "page": 0,
  "row": 0,
  "col": 0,
  "type": "button",
  "label": "COPY",
  "icon": { "name": "copy", "show_label": true },
  "action": {
    "kind": "shortcut",
    "keys": ["Ctrl", "Shift", "C"]
  }
}
```

### 2.2 Macro secuencial por scan-codes (`macro`)
Ideal para juegos (como AoE IV) o secuencias donde importa el tiempo entre pulsaciones. `event` puede ser `"tap"`, `"down"` o `"up"`.

```json
{
  "id": "btn_select_tc_queue",
  "page": 0,
  "row": 0,
  "col": 1,
  "type": "button",
  "label": "TC + ALDEANO",
  "icon": { "name": "castle", "show_label": true },
  "action": {
    "kind": "macro",
    "steps": [
      { "key": "H", "event": "tap", "delay_ms": 45 },
      { "key": "Q", "event": "tap", "delay_ms": 45 }
    ]
  }
}
```

### 2.3 Atajo dirigido a una app específica (`targeted_shortcut`)
Pone primero en foco el proceso indicado en `target_exe` (si está abierto) y luego envía `keys`.

```json
{
  "id": "btn_discord_mute",
  "page": 0,
  "row": 0,
  "col": 2,
  "type": "button",
  "label": "MUTE DISCORD",
  "icon": { "name": "mic_off", "show_label": true },
  "action": {
    "kind": "targeted_shortcut",
    "target_exe": "Discord.exe",
    "keys": ["Ctrl", "Shift", "M"]
  }
}
```

### 2.4 Abrir o enfocar aplicación (`launch_app`)
Lanza un `.exe` (o lo trae al frente si `focus_if_running` es `true`).

```json
{
  "id": "btn_steam",
  "page": 0,
  "row": 1,
  "col": 0,
  "type": "button",
  "label": "STEAM",
  "icon": { "name": "gamepad", "asset": null, "show_label": true },
  "action": {
    "kind": "launch_app",
    "target": "C:\\Program Files (x86)\\Steam\\steam.exe",
    "args": ["-silent"],
    "focus_if_running": true
  }
}
```

### 2.5 Abrir carpeta en el Explorador (`explorer`)
Acepta alias (`"downloads"`, `"documents"`, `"desktop"`, `"pictures"`, `"music"`, `"videos"`) o una ruta absoluta de Windows. Si omites `path`, abre el Explorador en Inicio.

```json
{
  "id": "btn_proyectos",
  "page": 0,
  "row": 1,
  "col": 1,
  "type": "button",
  "label": "PROYECTOS",
  "icon": { "name": "folder", "show_label": true },
  "action": {
    "kind": "explorer",
    "path": "O:\\Desarrollo"
  }
}
```

### 2.6 Abrir URL (`open_url`)
Acepta URLs `http://` o `https://` y las abre en el navegador predeterminado.

```json
{
  "id": "btn_github",
  "page": 1,
  "row": 0,
  "col": 0,
  "type": "button",
  "label": "GITHUB",
  "icon": { "name": "globe", "show_label": true },
  "action": {
    "kind": "open_url",
    "url": "https://github.com"
  }
}
```

### 2.7 Audio maestro, micrófono o proceso (`audio`)
`target`: `"master"`, `"mic"` o `"process"` (requiere `"target_exe"`).
`operation`: `"toggle_mute"`, `"mute"`, `"unmute"`, `"volume_up"`, `"volume_down"`.

```json
{
  "id": "btn_mute_spotify",
  "page": 1,
  "row": 0,
  "col": 1,
  "type": "button",
  "label": "MUTE SPOTIFY",
  "icon": { "name": "volume_off", "show_label": true },
  "action": {
    "kind": "audio",
    "target": "process",
    "target_exe": "Spotify.exe",
    "operation": "toggle_mute"
  }
}
```

### 2.8 Cambiar salida de audio (`audio_output`)
`operation`: `"cycle"` (alterna entre la lista `devices`, o todas si `[]`), `"set"` (fija `"device"`), o `"open_picker"` (`Win+Ctrl+V`).

```json
{
  "id": "btn_audio_switch",
  "page": 0,
  "row": 0,
  "col": 1,
  "type": "button",
  "label": "SALIDA AUDIO",
  "icon": { "name": "audio_switch", "show_label": true },
  "action": {
    "kind": "audio_output",
    "operation": "cycle",
    "devices": ["Headphones", "Speakers"]
  }
}
```

### 2.9 Transporte multimedia (`media`)
`operation`: `"play_pause"`, `"next"`, `"prev"`, `"stop"`, `"volume_up"`, `"volume_down"`, `"volume_mute"`.

```json
{
  "id": "btn_next_track",
  "page": 1,
  "row": 0,
  "col": 2,
  "type": "button",
  "label": "SIGUIENTE",
  "icon": { "name": "next", "show_label": true },
  "action": {
    "kind": "media",
    "operation": "next"
  }
}
```

### 2.10 Proyección de pantalla (`display`)
`mode`: `"panel"`, `"extend"`, `"clone"`, `"internal"`, `"external"`.

```json
{
  "id": "btn_extend_screen",
  "page": 1,
  "row": 0,
  "col": 3,
  "type": "button",
  "label": "EXTENDER",
  "icon": { "name": "monitor", "show_label": true },
  "action": {
    "kind": "display",
    "mode": "extend"
  }
}
```

### 2.11 Radios de Windows (`radio`)
`target`: `"wifi"` o `"bluetooth"`. `operation`: `"toggle"`, `"on"`, `"off"`.

```json
{
  "id": "btn_bluetooth",
  "page": 1,
  "row": 1,
  "col": 0,
  "type": "button",
  "label": "BLUETOOTH",
  "icon": { "name": "bluetooth", "show_label": true },
  "action": {
    "kind": "radio",
    "target": "bluetooth",
    "operation": "toggle"
  }
}
```

### 2.12 Acciones del sistema Windows (`system`)
`operation` válidas:
`"snip"`, `"task_view"`, `"task_manager"`, `"open_settings"` (con `"page"` opcional como `"sound"`, `"display"`, `"bluetooth"`), `"lock_workstation"`, `"start_menu"`, `"search"`, `"clipboard_history"`, `"emoji_picker"`, `"voice_typing"`, `"show_desktop"`, `"desktop_prev"`, `"desktop_next"`, `"desktop_new"`, `"snap_left"`, `"snap_right"`, `"snap_maximize"`.

```json
{
  "id": "btn_sound_settings",
  "page": 1,
  "row": 1,
  "col": 1,
  "type": "button",
  "label": "SONIDO WIN",
  "icon": { "name": "settings", "show_label": true },
  "action": {
    "kind": "system",
    "operation": "open_settings",
    "page": "sound"
  }
}
```

### 2.13 Energía (`power`)
`operation`: `"lock"`, `"sleep"`, `"hibernate"`, `"restart"`, `"shutdown"`.

```json
{
  "id": "btn_sleep_pc",
  "page": 1,
  "row": 1,
  "col": 2,
  "type": "button",
  "label": "SUSPENDER",
  "icon": { "name": "moon", "show_label": true },
  "action": {
    "kind": "power",
    "operation": "sleep"
  }
}
```

### 2.14 Comando directo (`command`)
Ejecuta un programa con argumentos (solo disponible vía edición manual de JSON por seguridad).

```json
{
  "id": "btn_open_wt_dir",
  "page": 1,
  "row": 1,
  "col": 3,
  "type": "button",
  "label": "TERMINAL",
  "icon": { "name": "terminal", "show_label": true },
  "action": {
    "kind": "command",
    "program": "wt.exe",
    "args": ["-d", "O:\\Desarrollo"]
  }
}
```

---

## 3. Nombres de teclas soportados (`keys` / `MacroStep.key`)

- **Modificadores:** `"Ctrl"`, `"Shift"`, `"Alt"`, `"Win"`, `"RCtrl"`, `"RShift"`, `"RAlt"`
- **Navegación:** `"Tab"`, `"Enter"`, `"Esc"`, `"Space"`, `"Backspace"`, `"Insert"`, `"Delete"`, `"Home"`, `"End"`, `"PageUp"`, `"PageDown"`, `"Left"`, `"Up"`, `"Right"`, `"Down"`
- **Función:** `"F1"` .. `"F24"`
- **Letras y números:** `"A"` .. `"Z"`, `"0"` .. `"9"`
- **Numpad:** `"Numpad0"` .. `"Numpad9"`
- **Símbolos:** `"."`, `","`, `"/"`, ``"`"``, `"-"`, `"="`, `";"`, `"'"`, `"["`, `"]"`, `"\\"`, `"PrintScreen"`, `"Pause"`

---

## 4. Ejemplo completo con 2 páginas

Guárdalo por ejemplo como `profiles/mi_juego.json`:

```json
{
  "schema_version": 1,
  "id": "mi_juego",
  "name": "AoE IV Custom",
  "target_exe": "RelicCardinal.exe",
  "target_exes": ["RelicCardinal.exe"],
  "grid": { "rows": 2, "cols": 4, "gap_px": 12 },
  "inherit_global_sidebar": true,
  "theme": {
    "background_mode": "desktop_wallpaper",
    "background_color": "#111214",
    "overlay_opacity": 0.55,
    "accent_color": "#D4AF37",
    "corner_shape": "squircle",
    "font_style": "monospace"
  },
  "items": [
    {
      "id": "p0_tc",
      "page": 0,
      "row": 0,
      "col": 0,
      "type": "button",
      "label": "TODOS TC",
      "icon": { "name": "castle", "show_label": true },
      "action": { "kind": "shortcut", "keys": ["Ctrl", "Shift", "H"] }
    },
    {
      "id": "p0_idle_vil",
      "page": 0,
      "row": 0,
      "col": 1,
      "type": "button",
      "label": "ALDEANO INACTIVO",
      "icon": { "name": "bell", "show_label": true },
      "action": { "kind": "shortcut", "keys": ["."] }
    },
    {
      "id": "p1_all_mil",
      "page": 1,
      "row": 0,
      "col": 0,
      "type": "button",
      "label": "EJÉRCITO",
      "icon": { "name": "swords", "show_label": true },
      "action": { "kind": "shortcut", "keys": ["Ctrl", "Shift", "A"] }
    },
    {
      "id": "p1_attack_move",
      "page": 1,
      "row": 0,
      "col": 1,
      "type": "button",
      "label": "FORMACIÓN",
      "icon": { "name": "shield", "show_label": true },
      "action": {
        "kind": "macro",
        "steps": [
          { "key": "Ctrl", "event": "down", "delay_ms": 15 },
          { "key": "1", "event": "tap", "delay_ms": 25 },
          { "key": "Ctrl", "event": "up", "delay_ms": 20 }
        ]
      }
    }
  ]
}
```
