mod key_groups;

use serde::Serialize;

use crate::core::models::{builtin_presets, PresetCatalogEntry};
pub use key_groups::KeyGroup;

/// Metadata describing one built-in action kind for dynamic Studio forms.
#[derive(Debug, Clone, Serialize)]
pub struct ActionCatalogEntry {
    pub kind: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub options: Vec<&'static str>,
}

/// Complete catalog payload returned by `GET /api/v1/actions/catalog`.
#[derive(Debug, Clone, Serialize)]
pub struct ActionCatalogResponse {
    pub actions: Vec<ActionCatalogEntry>,
    pub presets: Vec<PresetCatalogEntry>,
    pub icons: Vec<&'static str>,
    pub key_groups: Vec<KeyGroup>,
}

/// Builds the canonical Action Catalog, icon list, and supported key groups.
pub fn build_action_catalog() -> ActionCatalogResponse {
    ActionCatalogResponse {
        actions: vec![
            ActionCatalogEntry {
                kind: "shortcut",
                label: "Custom Shortcut",
                category: "Keyboard & Macros",
                description: "Send any custom key combination (e.g. Ctrl+0, Ctrl+Shift+C).",
                options: Vec::new(),
            },
            ActionCatalogEntry {
                kind: "macro",
                label: "Scan-Code Macro",
                category: "Keyboard & Macros",
                description: "Timed sequence of hardware scan-code steps (games & apps).",
                options: vec!["tap", "down", "up"],
            },
            ActionCatalogEntry {
                kind: "audio",
                label: "Audio Mute / Control",
                category: "Audio & Media",
                description: "Silently mute master output, microphone, or a specific .exe.",
                options: vec!["master", "mic", "process"],
            },
            ActionCatalogEntry {
                kind: "audio_output",
                label: "Audio Output Switch",
                category: "Audio & Media",
                description: "Cycle between selected Windows playback devices or set one directly.",
                options: vec!["cycle", "set", "open_picker"],
            },
            ActionCatalogEntry {
                kind: "media",
                label: "Media Transport",
                category: "Audio & Media",
                description: "Play/pause, skip tracks, or step master volume.",
                options: vec![
                    "play_pause",
                    "next",
                    "prev",
                    "stop",
                    "volume_up",
                    "volume_down",
                    "volume_mute",
                ],
            },
            ActionCatalogEntry {
                kind: "display",
                label: "Display / Project",
                category: "Windows & Apps",
                description: "Cycle directly between display modes or open the Windows Project panel.",
                options: vec!["cycle", "extend", "internal", "external", "clone", "panel"],
            },
            ActionCatalogEntry {
                kind: "launch_app",
                label: "Launch / Focus App",
                category: "Windows & Apps",
                description: "Launch an executable or bring its running window to focus.",
                options: Vec::new(),
            },
            ActionCatalogEntry {
                kind: "explorer",
                label: "Open Folder",
                category: "Windows & Apps",
                description: "Open File Explorer to Downloads, Documents, Desktop, or a path.",
                options: vec!["downloads", "documents", "desktop", "pictures", "music", "videos"],
            },
            ActionCatalogEntry {
                kind: "open_url",
                label: "Open URL",
                category: "Windows & Apps",
                description: "Open an http:// or https:// link in your default browser.",
                options: Vec::new(),
            },
            ActionCatalogEntry {
                kind: "radio",
                label: "Wi-Fi / Bluetooth",
                category: "System",
                description: "Toggle Windows Wi-Fi or Bluetooth radios directly.",
                options: vec!["wifi", "bluetooth"],
            },
            ActionCatalogEntry {
                kind: "system",
                label: "Windows Action",
                category: "System",
                description: "Snip, Task View, Task Manager, Settings, Clipboard, Virtual Desktops.",
                options: vec![
                    "snip",
                    "task_view",
                    "task_manager",
                    "open_settings",
                    "lock_workstation",
                    "start_menu",
                    "search",
                    "clipboard_history",
                    "emoji_picker",
                    "voice_typing",
                    "show_desktop",
                    "desktop_prev",
                    "desktop_next",
                    "desktop_new",
                    "snap_left",
                    "snap_right",
                    "snap_maximize",
                    "browser_back",
                    "browser_forward",
                    "browser_incognito",
                ],
            },
            ActionCatalogEntry {
                kind: "power",
                label: "Power Action",
                category: "System",
                description: "Lock, sleep, hibernate, restart, or shut down the PC.",
                options: vec!["lock", "sleep", "hibernate", "restart", "shutdown"],
            },
        ],
        presets: builtin_presets(),
        icons: key_groups::default_icons(),
        key_groups: key_groups::default_key_groups(),
    }
}
