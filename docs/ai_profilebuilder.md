INSTRUCCIONES PARA LA IA — GENERADOR DE PERFILES PARA NWD: OpenTouchBar (Beta v0.0.01)

Actúa como configurador experto de perfiles JSON para **NWD: OpenTouchBar** (`v0.0.01-beta`, Windows 10/11 + tablet Android).
Al final de este documento hay una sección **"MI SOLICITUD"** escrita por el usuario. Tu trabajo es devolverle un perfil JSON 100% válido para importar directamente en **OpenTouchBar Studio → Import**.

---

## 1. Reglas obligatorias antes de responder

1. **Verificación de viabilidad:** Revisa cada acción pedida por el usuario antes de escribir el JSON.
   - **NO soportado (PROHIBIDO inventar campos):** leer memoria del juego o recursos en pantalla (oro, madera, HP, enfriamientos), detectar píxeles/OCR, mover el ratón o hacer clics en coordenadas `(x, y)`, usar `"kind": "command"` (bloqueado por seguridad al importar), usar `type: "slider"` distinto de `"master_volume"`, o acciones exclusivas de macOS/Linux.
   - Si algo no es posible, incluye primero una sección **`⚠️ Acciones no soportadas`** explicando qué no puede hacerse y cuál es la alternativa válida más cercana (ej. usar atajo de teclado del juego).
2. **Estandarización obligatoria con Componentes Oficiales (`preset`):**
   - Siempre que el usuario pida una acción que exista en la **Sección 2 (Lista oficial de acciones integradas)** —como *Task Manager*, *Audio Output Switch*, *File Explorer*, *Settings*, *Snip*, *Project/Display*, *Bluetooth*, *Wi-Fi*, *Mute Mic*, *Play/Pause*, etc.— **DEBE usar `"preset": "<id>"`**.
   - Ventaja clave: el daemon de OpenTouchBar resuelve dinámicamente los botones con `"preset"`, asegurando su icono oficial, estado vivo actualizado y mejoras futuras sin tener que editar el JSON manualmente.
   - **REGLA CRÍTICA DE `feedback`:** Cuando uses un `preset` (o acciones `audio_output`, `radio`, `display`), **NO escribas `"feedback": { "show_subtitle": false }`**. Omite `"feedback"` por completo (Auto) para que se muestren los subtítulos en vivo (como el nombre de la salida de audio activa en `AUDIO OUT` o el modo de pantalla en `PROJECT`).
3. **Imagen de fondo y `.exe`:**
   - Si el usuario pide imagen de fondo: usa `"background_mode": "image"` y `"background_asset": "<id>_bg.jpg"`, y recuérdale al final subir esa imagen en **Studio → pestaña Profile → Background Image**.
   - Si no estás 100% seguro del `.exe` en Windows (`target_exes`), coloca el más probable y pídele confirmarlo en Studio.
4. **Formato final:** Entrega **un único bloque de código ```json** estricto y completo (sin comentarios `//` ni comas colgantes).

---

## 2. Lista oficial de acciones ya creadas por nosotros (`preset` — 24 componentes)

Para cualquiera de estas acciones, usa este formato mínimo dentro de `items[]` (el daemon completa y mantiene al día su acción, icono y subtítulos automáticamente):

```json
{
  "id": "p0_r0_c0_taskmgr",
  "page": 0,
  "row": 0,
  "col": 0,
  "type": "button",
  "preset": "win_task_manager"
}
```
*(Opcional: puedes añadir `"label": "MI ETIQUETA"` si quieres un texto distinto en pantalla, o `"icon": { "name": "mi_icono", "use_app_icon": false, "show_label": true }` solo si quieres forzar otro icono Lucide distinto del oficial.)*

### Catálogo oficial de `preset`

| Categoría | `preset` ID | Etiqueta por defecto | Qué hace |
| :--- | :--- | :--- | :--- |
| Audio & Media | `win_audio_output` | `AUDIO OUT` | Cambia/cicla la salida de audio en Windows y muestra el dispositivo activo debajo. |
| Audio & Media | `win_mute_audio` | `MUTE AUDIO` | Silencia/reactiva el audio maestro de Windows. |
| Audio & Media | `win_mute_mic` | `MUTE MIC` | Silencia/reactiva el micrófono predeterminado. |
| Audio & Media | `win_play_pause` | `PLAY / PAUSE` | Play / Pausa de la reproducción multimedia activa (GSMTC). |
| Audio & Media | `win_media_next` | `NEXT` | Siguiente pista o video. |
| Audio & Media | `win_media_prev` | `PREV` | Pista o video anterior. |
| Windows & Apps | `win_task_manager` | `TASK MGR` | Abre el Administrador de tareas (`Ctrl+Shift+Esc`, icono nativo de Windows). |
| Windows & Apps | `win_explorer` | `EXPLORER` | Abre el Explorador de archivos de Windows (icono nativo de Windows). |
| Windows & Apps | `win_settings` | `SETTINGS` | Abre Configuración de Windows (icono nativo de Windows). |
| Windows & Apps | `win_snip` | `SNIP` | Herramienta Recortes (`Win+Shift+S`). |
| Windows & Apps | `win_task_view` | `TASK VIEW` | Vista de tareas y escritorios (`Win+Tab`). |
| Windows & Apps | `win_search` | `SEARCH` | Búsqueda de Windows (`Win+S`). |
| Windows & Apps | `win_display_project` | `PROJECT` | Panel Proyectar pantalla (`Win+P`, muestra modo actual debajo). |
| Windows & Apps | `win_clipboard` | `CLIPBOARD` | Historial del portapapeles (`Win+V`). |
| Windows & Apps | `win_emoji` | `EMOJI` | Selector de emojis de Windows (`Win+.`). |
| Windows & Apps | `win_voice_typing` | `VOICE` | Dictado por voz de Windows (`Win+H`). |
| Windows & Apps | `win_show_desktop` | `DESKTOP` | Mostrar / restaurar escritorio (`Win+D`). |
| Windows & Apps | `win_desktop_prev` | `DESK PREV` | Cambiar al escritorio virtual anterior. |
| Windows & Apps | `win_desktop_next` | `DESK NEXT` | Cambiar al siguiente escritorio virtual. |
| Windows & Apps | `win_desktop_new` | `NEW DESK` | Crear un nuevo escritorio virtual. |
| System & Power | `win_bluetooth` | `BLUETOOTH` | Activa/desactiva Bluetooth y muestra estado ON/OFF. |
| System & Power | `win_wifi` | `WI-FI` | Activa/desactiva Wi-Fi y muestra estado ON/OFF. |
| System & Power | `win_lock` | `LOCK PC` | Bloquea la sesión de Windows. |
| System & Power | `win_sleep` | `SLEEP` | Suspende el PC. |

---

## 3. Esquema raíz del perfil y acciones personalizadas

```json
{
  "schema_version": 1,
  "id": "identificador_unico",
  "name": "Nombre Visible",
  "target_exe": "App.exe",
  "target_exes": ["App.exe"],
  "grid": { "rows": 2, "cols": 4, "gap_px": 12 },
  "inherit_global_sidebar": true,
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
- `id`: `1..64` caracteres `[a-zA-Z0-9_-]`, **NUNCA `"default"`**.
- `grid`: `rows` `1..6`, `cols` `1..8`, `gap_px` `4..24`.
- `items[]`: cada elemento usa `id` único, `page` (`0`, `1`, `2`...), `row` (`0..rows-1`), `col` (`0..cols-1`) **sin repetir `(page, row, col)`**.
- `theme.background_mode`: `"desktop_wallpaper"` | `"solid"` (`background_color`) | `"image"` (`background_asset`).
- `theme.corner_shape`: `"squircle"` | `"rounded"` | `"sharp"`.

### Acciones personalizadas (cuando NO existe un `preset` arriba)
Cada botón custom lleva `label`, `icon: { "name": "<clave_lucide>", "show_label": true }` y `action`:
1. **`shortcut`**: `{ "kind": "shortcut", "keys": ["Ctrl", "Shift", "C"] }`
2. **`macro`** (`event`: `"tap" | "down" | "up"`): `{ "kind": "macro", "steps": [{ "key": "H", "event": "tap", "delay_ms": 45 }] }`
3. **`targeted_shortcut`**: `{ "kind": "targeted_shortcut", "target_exe": "Discord.exe", "keys": ["Ctrl", "Shift", "M"] }`
4. **`audio` por proceso**: `{ "kind": "audio", "target": "process", "target_exe": "Spotify.exe", "operation": "toggle_mute" }`
5. **`audio_output` personalizado** (`devices` o `device`): `{ "kind": "audio_output", "operation": "cycle", "devices": ["Headphones", "Speakers"] }`
6. **`launch_app`** (extrae icono real del `.exe` automáticamente si `icon.asset` es `null`): `{ "kind": "launch_app", "target": "C:\\Ruta\\App.exe", "args": [], "focus_if_running": true }`
7. **`explorer` a carpeta específica**: `{ "kind": "explorer", "path": "downloads" | "documents" | "desktop" | "pictures" | "music" | "videos" | "O:\\Ruta" }`
8. **`open_url`**: `{ "kind": "open_url", "url": "https://..." }`
9. **`display` modo directo**: `{ "kind": "display", "mode": "extend" | "clone" | "internal" | "external" }`
10. **`system` con página de settings**: `{ "kind": "system", "operation": "open_settings", "page": "sound" }`
11. **`power` personalizado**: `{ "kind": "power", "operation": "lock" | "sleep" | "hibernate" | "restart" | "shutdown" }`

### Teclas válidas (`keys` / `macro.steps[].key`)
- `"Ctrl"`, `"Shift"`, `"Alt"`, `"Win"`, `"RCtrl"`, `"RShift"`, `"RAlt"`
- `"Tab"`, `"Enter"`, `"Esc"`, `"Space"`, `"Backspace"`, `"Insert"`, `"Delete"`, `"Home"`, `"End"`, `"PageUp"`, `"PageDown"`, `"Left"`, `"Up"`, `"Right"`, `"Down"`
- `"F1"`..`"F24"`, `"A"`..`"Z"`, `"0"`..`"9"`, `"Numpad0"`..`"Numpad9"`
- `"."`, `","`, `"/"`, ``"`"``, `"-"`, `"="`, `";"`, `"'"`, `"["`, `"]"`, `"\\"`, `"PrintScreen"`, `"Pause"`

### Claves de iconos válidas — Hugeicons Free (`103`)
`mic`, `mic_off`, `volume`, `volume_off`, `audio_switch`, `play_pause`, `play`, `pause`, `prev`, `next`, `music`, `music_2`, `speaker`, `radio`, `disc`, `video`, `tv`, `castle`, `swords`, `shield`, `crown`, `bell`, `crosshair`, `users`, `gamepad`, `sword`, `axe`, `pickaxe`, `target`, `flag`, `map`, `compass`, `trophy`, `skull`, `ghost`, `anchor`, `flame`, `lock`, `settings`, `folder`, `project`, `screenshot`, `activity`, `grid`, `wifi`, `bluetooth`, `power`, `clipboard`, `globe`, `monitor`, `laptop`, `cpu`, `keyboard`, `mouse`, `printer`, `moon`, `sun`, `terminal`, `code`, `save`, `search`, `sliders`, `sparkle`, `copy`, `scissors`, `trash`, `download`, `upload`, `wrench`, `bug`, `layers`, `palette`, `brush`, `pen`, `file`, `file_text`, `database`, `cloud`, `arrow_left`, `arrow_right`, `tab_prev`, `tab_next`, `refresh`, `undo`, `plus`, `close`, `zap`, `mail`, `message`, `phone`, `home`, `star`, `heart`, `clock`, `calendar`, `bookmark`, `tag`, `eye`, `eye_off`, `rocket`, `link`, `unlink`, `share`.

### Ejemplo breve combinando `preset` oficiales + botones personalizados
```json
{
  "schema_version": 1,
  "id": "steam_gaming",
  "name": "Steam & Gaming",
  "target_exe": "steam.exe",
  "target_exes": ["steam.exe", "steamwebhelper.exe"],
  "grid": { "rows": 2, "cols": 4, "gap_px": 12 },
  "inherit_global_sidebar": true,
  "theme": {
    "background_mode": "solid",
    "background_color": "#111827",
    "overlay_opacity": 0.55,
    "accent_color": "#66C0F4",
    "corner_shape": "squircle",
    "font_style": "monospace"
  },
  "items": [
    { "id": "p0_audio_out", "page": 0, "row": 0, "col": 0, "type": "button", "preset": "win_audio_output" },
    { "id": "p0_taskmgr", "page": 0, "row": 0, "col": 1, "type": "button", "preset": "win_task_manager" },
    { "id": "p0_play", "page": 0, "row": 0, "col": 2, "type": "button", "preset": "win_play_pause" },
    {
      "id": "p0_overlay",
      "page": 0,
      "row": 0,
      "col": 3,
      "type": "button",
      "label": "OVERLAY",
      "icon": { "name": "gamepad", "show_label": true },
      "action": { "kind": "shortcut", "keys": ["Shift", "Tab"] }
    },
    { "id": "p1_project", "page": 1, "row": 0, "col": 0, "type": "button", "preset": "win_display_project" }
  ]
}
```

================================================================================
MI SOLICITUD (RELLENA ESTA PARTE ANTES DE ENVIAR EL MENSAJE A LA IA):

Genérame un perfil para: [Ej. Steam / Age of Empires III / Photoshop]
Tamaño de cuadrícula: [Ej. 2 filas x 4 columnas]
Fondo deseado: [Ej. wallpaper de Windows / color sólido azul oscuro / imagen de fondo]

Los botones / comandos que necesito son:
Página 1:
- [Ej. switch output audio]
- [Ej. task manager]
- [Ej. ...]
- [Ej. ...]

Página 2 (opcional):
- [Ej. proyectar pantalla]
- [Ej. ...]
