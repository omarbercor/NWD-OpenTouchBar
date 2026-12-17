# Esquema de Perfiles y Configuración — NWD: OpenTouchBar (`v0.0.01-beta`)

Esta referencia documenta **cada campo, tipo, valor permitido y valor por defecto** aceptado en los archivos de perfil (`profiles/*.json`) y en la configuración global del host (`config.json`).

> Para ejemplos detallados de los 14 tipos de acciones (`action.kind`) y nombres de teclas, consulta la [Guía de Acciones JSON](./ACTIONS_JSON_GUIDE.md).

---

## 1. Ubicación de archivos

| Archivo / Carpeta | Ruta | Propósito |
| :--- | :--- | :--- |
| Perfiles de aplicación | `profiles/<id>.json` | Definición de cuadrícula, tema, sidebar y botones por app. |
| Assets (fondos e iconos PNG/JPG) | `profiles/assets/` | Fondos personalizados, wallpaper sincronizado (`desktop_wallpaper.jpg`) e iconos extraídos (`appicon_*.png`). |
| Configuración global del daemon | `%APPDATA%\PhoenixDeck\config.json` | Puerto, `pairing_token`, umbrales de telemetría y `global_defaults`. |
| Sobrescritura de ruta de config | Variable de entorno `PHOENIXDECK_CONFIG_DIR` | Opcional: reemplaza `%APPDATA%\PhoenixDeck` para pruebas o instalaciones portables. |

---

## 2. Estructura raíz de un perfil (`profiles/<id>.json`)

| Campo | Tipo | Obligatorio | Por defecto | Descripción y valores permitidos |
| :--- | :--- | :--- | :--- | :--- |
| `schema_version` | `number` (`u32`) | Sí | `1` | Versión del formato de perfil. Debe ser `1`. |
| `id` | `string` | Sí | — | Identificador único del perfil (`1..64` caracteres ASCII: letras, números, `-` o `_`). El perfil `"default"` está protegido y no se puede eliminar. |
| `name` | `string` | Sí | — | Nombre legible mostrado en Studio y notificaciones de cambio de perfil. |
| `target_exe` | `string \| null` | No | `null` | Campo heredado (legacy) para vincular un único `.exe` (insensible a mayúsculas). Prefiere `target_exes`. |
| `target_exes` | `string[]` | No | `[]` | Lista de ejecutables (ej. `["firefox.exe", "zen.exe"]`) cuya ventana activa cambia automáticamente la tablet a este perfil. |
| `grid` | `object` | Sí | — | Dimensiones de la cuadrícula de botones (ver sección 3). |
| `inherit_global_sidebar` | `boolean` | No | `true` | Si es `true`, el daemon reemplaza `sidebar` en tiempo real por `global_defaults.default_sidebar` de `config.json`. |
| `sidebar` | `object \| null` | No | `null` | Barra lateral derecha personalizada. Solo surte efecto si `inherit_global_sidebar` es `false` (ver sección 5). |
| `idle_mode` | `object \| null` | No | `null` | Configuración de modo reposo (`renderer`, `after_seconds`). *Nota Beta 0.0.01: se valida y persiste en JSON; el salvapantallas visual en la tablet está planificado para post-beta.* |
| `theme` | `object` | Sí | — | Apariencia visual del perfil (ver sección 4). |
| `items` | `DeckItem[]` | No | `[]` | Lista de botones, sliders o tiles dentro de la cuadrícula principal (ver sección 6). |

---

## 3. Objeto `grid`

| Campo | Tipo | Obligatorio | Por defecto | Rango / Notas |
| :--- | :--- | :--- | :--- | :--- |
| `rows` | `number` (`u16`) | Sí | `2` (recomendado) | Entero entre `1` y `6`. El daemon rechaza valores fuera de `1..=6`. |
| `cols` | `number` (`u16`) | Sí | `4` (recomendado) | Entero entre `1` y `8`. El daemon rechaza valores fuera de `1..=8`. |
| `gap_px` | `number` (`u16`) | No | `12` | Separación entre botones. En la tablet Android se escala a `dp` con límite visual entre `4` y `24`. |

---

## 4. Objeto `theme`

```json
"theme": {
  "background_mode": "desktop_wallpaper",
  "background_color": "#111214",
  "background_asset": null,
  "background_hash": null,
  "overlay_opacity": 0.55,
  "accent_color": "#FF5A1F",
  "corner_shape": "squircle",
  "font_style": "monospace"
}
```

| Campo | Tipo | Por defecto | Valores permitidos y comportamiento |
| :--- | :--- | :--- | :--- |
| `background_mode` | `string` | `"desktop_wallpaper"` | • `"desktop_wallpaper"`: sincroniza automáticamente el fondo de escritorio actual de Windows (`profiles/assets/desktop_wallpaper.jpg`).<br>• `"solid"`: usa el color sólido definido en `background_color`.<br>• `"image"`: muestra la imagen definida en `background_asset` dentro de `profiles/assets/`. |
| `background_color` | `string` | `"#111214"` | Color hexadecimal `#RRGGBB` o `#AARRGGBB`. Se aplica cuando `background_mode` es `"solid"` (y como color base de respaldo). |
| `background_asset` | `string \| null` | `null` | Nombre de archivo en `profiles/assets/` (ej. `"aoe4_bg.jpg"`). Solo se renderiza cuando `background_mode` es `"image"`. |
| `background_hash` | `string \| null` | `null` | Opcional. Hash SHA-256 usado internamente para caché de assets. |
| `overlay_opacity` | `number` (`f32`) | `0.55` | Opacidad de la capa oscura sobre wallpaper o imagen para mantener contraste (`0.0` a `0.95`). |
| `accent_color` | `string` | `"#FF5A1F"` | Color hexadecimal `#RRGGBB` usado para estados activos de botones del perfil y acento en Studio. |
| `corner_shape` | `string` | `"squircle"` | Geometría de esquinas de botones y controles:<br>• `"squircle"`: curva continua estilo Apple.<br>• `"rounded"`: esquinas redondeadas estándar.<br>• `"sharp"`: esquinas rectas a 90°. |
| `font_style` | `string` | `"monospace"` | Valores esperados: `"monospace"` o `"sans"`. *Nota Beta 0.0.01: se guarda y sincroniza en el esquema; en la tablet Android actual la telemetría y el reloj usan tipografía monoespaciada fija y las etiquetas usan sans-serif negrita.* |

---

## 5. Objeto `sidebar` y herencia global (`inherit_global_sidebar`)

La barra lateral derecha vertical suele alojar controles siempre accesibles (silenciar micrófono, silenciar audio, slider de volumen maestro, bloquear PC).

- Si `"inherit_global_sidebar": true` (valor por defecto), la tablet recibe automáticamente `global_defaults.default_sidebar` definido en `config.json`.
- Si `"inherit_global_sidebar": false`, la tablet usa el objeto `sidebar` propio del perfil:

```json
"inherit_global_sidebar": false,
"sidebar": {
  "visible": true,
  "items": [
    {
      "id": "btn_side_mute_mic",
      "page": 0,
      "row": 0,
      "col": 0,
      "type": "button",
      "label": "MUTE MIC",
      "icon": { "name": "mic", "active_name": "mic_off", "asset": null, "show_label": false },
      "action": { "kind": "audio", "target": "mic", "operation": "toggle_mute" }
    },
    {
      "id": "slider_side_vol",
      "page": 0,
      "row": 1,
      "col": 0,
      "type": "slider",
      "label": "VOL",
      "control": "master_volume",
      "min": 0,
      "max": 100
    }
  ]
}
```

| Campo | Tipo | Por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `visible` | `boolean` | `true` | Muestra u oculta por completo la columna lateral derecha en la tablet. |
| `items` | `DeckItem[]` | `[]` | Lista ordenada verticalmente (por `row`). Puede contener elementos `type: "button"` y `type: "slider"`. |

---

## 6. Elementos de `items[]` (`DeckItem`)

Cada elemento dentro de `items` o `sidebar.items` acepta estos campos:

| Campo | Tipo | Obligatorio | Por defecto | Descripción |
| :--- | :--- | :--- | :--- | :--- |
| `id` | `string` | Sí | — | Identificador único dentro del perfil (se usa en `TRIGGER_ACTION` y `ITEM_STATES`). |
| `preset` | `string \| null` | No | `null` | ID de un componente oficial integrado (ej. `"win_audio_output"`, `"win_task_manager"`, `"win_display_project"`). El daemon sincroniza automáticamente su `action` estándar y rellena `label`/`icon` si faltan. |
| `page` | `number` (`u16`) | No | `0` | Página del grid donde aparece (`0` = página 1, `1` = página 2...). Si todas las acciones están en página `0`, la barra de puntos se oculta. |
| `row`, `col` | `number` (`u16`) | Sí | — | Coordenadas base en la cuadrícula (base `0`). |
| `row_span`, `col_span` | `number` (`u16`) | No | `1` | Celdas ocupadas vertical u horizontalmente. |
| `type` | `string` | Sí | — | `"button"`, `"slider"` o `"telemetry"`. |
| `label` | `string \| null` | No | `null` | Texto del botón o título del slider. |
| `icon` | `object \| string \| null` | No | `null` | Especificación del icono (ver 6.1). |
| `icon_hash` | `string \| null` | No | `null` | Hash interno de caché si usa asset de imagen. |
| `action` | `object \| null` | No | `null` | Acción ejecutada por `type: "button"` (ver [ACTIONS_JSON_GUIDE.md](./ACTIONS_JSON_GUIDE.md)). |
| `feedback` | `object \| null` | No | `null` | Personalización de estado visual vivo (ver 6.2). |
| `control` | `string \| null` | No | `null` | Para `type: "slider"`: actualmente `"master_volume"`. |
| `min`, `max` | `number \| null` | No | `0` / `100` | Rango entero del slider (`min` a `max`). |
| `metrics` | `string[]` | No | `[]` | Campo reservado para futuros tiles `type: "telemetry"` dentro del grid. |

### 6.1 Objeto `icon`

Formato recomendado (detallado):
```json
"icon": {
  "name": "mic",
  "active_name": "mic_off",
  "asset": null,
  "show_label": true
}
```

| Campo | Tipo | Por defecto | Descripción |
| :--- | :--- | :--- | :--- |
| `name` | `string \| null` | `null` | Clave Lucide en reposo (ver sección 8). |
| `active_name` | `string \| null` | `null` | Clave Lucide alternativa cuando el estado vivo del botón está activo (ej. micrófono silenciado). |
| `asset` | `string \| null` | `null` | Nombre de archivo PNG/JPG personalizado en `profiles/assets/`. Tiene prioridad visual sobre `name`. Con `asset: null` y `use_app_icon` distinto de `false`, el daemon extrae automáticamente el icono real a color (`appicon_*.png`) para `launch_app`, `explorer` y `system` (`task_manager`, `open_settings`, `search`, `snip`). |
| `use_app_icon` | `boolean \| null` | `null` (`true` auto) | Si es `false`, desactiva la extracción automática de icono nativo Windows para conservar exactamente el icono Lucide elegido (`name`). |
| `show_label` | `boolean` | `true` | Si es `false`, oculta la etiqueta debajo del icono en la tablet. |

También se acepta el formato simplificado legacy `"icon": "mi_icono.png"` (equivale a un asset de imagen).

### 6.2 Objeto `feedback`

Permite personalizar cómo responde visualmente un botón ante estados vivos reportados por Windows (silencio, reproducción multimedia, Bluetooth, Wi-Fi, pantalla, etc.).

```json
"feedback": {
  "active_state": "accent",
  "show_subtitle": true
}
```

| Campo | Tipo | Por defecto | Valores permitidos |
| :--- | :--- | :--- | :--- |
| `active_state` | `string \| null` | `null` | `"none"` (sin resalte), `"subtle"` (resalte tenue), `"accent"` (color de acento del perfil) o `"danger"` (rojo de alerta). |
| `show_subtitle` | `boolean \| null` | `null` | Si es `true`, muestra subtítulo dinámico cuando la acción provee estado (ej. dispositivo de audio activo o porcentaje). |

---

## 7. Configuración global del host (`config.json`)

El daemon crea `%APPDATA%\PhoenixDeck\config.json` automáticamente en el primer arranque si no existe. **No compartas este archivo ni lo subas a Git**, ya que contiene tu `pairing_token` secreto.

```json
{
  "bind_addr": "127.0.0.1:9120",
  "pairing_token": "<64_HEX_CHARS_AUTOGENERADOS>",
  "poll_interval_ms": 350,
  "telemetry_thresholds": {
    "cpu_percent": { "warn": 75.0, "danger": 90.0 },
    "ram_percent": { "warn": 80.0, "danger": 92.0 },
    "gpu_temp_c": { "warn": 65.0, "danger": 80.0 },
    "gpu_percent": { "warn": 85.0, "danger": 96.0 }
  },
  "global_defaults": {
    "accent_color": "#FF5A1F",
    "corner_shape": "squircle",
    "background_mode": "desktop_wallpaper",
    "background_color": "#111214",
    "overlay_opacity": 0.55,
    "default_sidebar": {
      "visible": true,
      "items": []
    }
  }
}
```

### Campos de `config.json`

| Campo | Por defecto | Descripción |
| :--- | :--- | :--- |
| `bind_addr` | `"127.0.0.1:9120"` | Dirección y puerto loopback donde escucha HTTP y WebSocket. |
| `pairing_token` | Token hex CSPRNG de 256 bits | Secreto Bearer requerido por Studio y por el handshake WebSocket `HELLO`. |
| `poll_interval_ms` | `350` | Frecuencia de sondeo de ventana activa en Windows (ms). |
| `telemetry_thresholds` | Ver JSON superior | Umbrales `{ warn, danger }` (deben cumplir `0 <= warn <= danger`). Por debajo de `warn` la telemetría se muestra en gris neutro (calm-tech), entre `warn` y `danger` en amarillo, y desde `danger` en rojo. |
| `global_defaults` | Ver JSON superior | Apariencia base heredada por nuevos perfiles (y aplicable en lote desde Studio) más `default_sidebar` (por defecto incluye: `btn_side_mute_mic`, `btn_side_mute_audio`, `slider_side_vol` y `btn_side_lock`). |

---

## 8. Catálogo completo de iconos integrados — Hugeicons Free (103 claves)

Todas las claves siguientes corresponden a iconos vectoriales `VectorDrawable` de **Hugeicons Free** incluidos de fábrica en Android y renderizados con `@hugeicons/react` en OpenTouchBar Studio. Úsalas en `icon.name` o `icon.active_name`.

### Media & Audio (17)
| Clave | Descripción | Clave | Descripción | Clave | Descripción |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `mic` | Micrófono | `play` | Reproducir | `speaker` | Altavoz |
| `mic_off` | Micrófono silenciado | `pause` | Pausar | `radio` | Radio / Stream |
| `volume` | Volumen | `prev` | Pista anterior | `disc` | Disco |
| `volume_off` | Audio silenciado | `next` | Pista siguiente | `video` | Video |
| `audio_switch` | Salida de audio | `music` | Música | `tv` | TV / Streaming |
| `play_pause` | Play / Pausa | `music_2` | Pista musical | | |

### Gaming & Strategy (20)
| Clave | Descripción | Clave | Descripción | Clave | Descripción |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `castle` | Centro urbano / Base | `gamepad` | Mando / Juego | `trophy` | Trofeo |
| `swords` | Ejército / Militar | `sword` | Espada | `skull` | Calavera |
| `shield` | Defensa / Formación | `axe` | Hacha / Madera | `ghost` | Sigilo / Fantasma |
| `crown` | Capital / Héroe | `pickaxe` | Minería / Recolección | `anchor` | Naval / Muelle |
| `bell` | Alerta / Inactivos | `target` | Objetivo | `flame` | Fuego / Ataque |
| `crosshair` | Enfocar objetivo | `flag` | Bandera / Punto | | |
| `users` | Grupo / Aldeanos | `map` | Mapa | | |
| | | `compass` | Explorador / Scout | | |

### System & Windows (20)
| Clave | Descripción | Clave | Descripción | Clave | Descripción |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `lock` | Bloquear equipo | `wifi` | Wi-Fi | `cpu` | Procesador |
| `settings` | Configuración | `bluetooth` | Bluetooth | `keyboard` | Teclado |
| `folder` | Carpeta / Explorador | `power` | Energía | `mouse` | Ratón |
| `project` | Proyectar pantalla | `clipboard` | Portapapeles | `printer` | Impresora |
| `screenshot` | Captura / Recorte | `globe` | Navegador / Web | `moon` | Suspender / Noche |
| `activity` | Administrador de tareas | `monitor` | Monitor | `sun` | Brillo / Día |
| `grid` | Vista de tareas | `laptop` | Portátil | | |

### Apps & Dev (21)
| Clave | Descripción | Clave | Descripción | Clave | Descripción |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `terminal` | Terminal | `copy` | Copiar | `palette` | Paleta / Tema |
| `code` | Código / IDE | `scissors` | Cortar | `brush` | Pincel / Diseño |
| `save` | Guardar | `trash` | Eliminar | `pen` | Editar / Lápiz |
| `search` | Buscar | `download` | Descargar | `file` | Archivo |
| `sliders` | Comandos / Ajustes | `upload` | Subir | `file_text` | Documento |
| `sparkle` | Formatear / Magia | `wrench` | Compilar / Reparar | `database` | Base de datos |
| | | `bug` | Depurar / Debug | `cloud` | Nube |
| | | `layers` | Capas | | |

### Navigation (8)
| Clave | Descripción | Clave | Descripción | Clave | Descripción |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `arrow_left` | Atrás | `tab_prev` | Pestaña anterior | `undo` | Deshacer / Volver |
| `arrow_right` | Adelante | `tab_next` | Pestaña siguiente | `plus` | Añadir |
| | | `refresh` | Recargar | `close` | Cerrar |

### General (17)
| Clave | Descripción | Clave | Descripción | Clave | Descripción |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `zap` | Acción rápida | `clock` | Reloj / Hora | `rocket` | Lanzar |
| `mail` | Correo | `calendar` | Calendario | `link` | Enlazar / Conectado |
| `message` | Chat / Mensajes | `bookmark` | Marcador | `unlink` | Desconectado |
| `phone` | Llamada | `tag` | Etiqueta | `share` | Compartir |
| `home` | Inicio | `eye` | Mostrar | | |
| `star` | Estrella | `eye_off` | Ocultar | | |
| `heart` | Favorito | | | | |
