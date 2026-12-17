use serde::Serialize;

/// Logical key group shown in the Studio shortcut/macro picker.
#[derive(Debug, Clone, Serialize)]
pub struct KeyGroup {
    pub group: &'static str,
    pub keys: Vec<&'static str>,
}

pub(super) fn default_icons() -> Vec<&'static str> {
    vec![
        "activity",
        "arrow_left",
        "arrow_right",
        "audio_switch",
        "bell",
        "bluetooth",
        "castle",
        "clipboard",
        "close",
        "code",
        "crosshair",
        "crown",
        "folder",
        "globe",
        "grid",
        "lock",
        "mic",
        "mic_off",
        "next",
        "pause",
        "play",
        "play_pause",
        "plus",
        "power",
        "prev",
        "project",
        "refresh",
        "save",
        "screenshot",
        "search",
        "settings",
        "shield",
        "sliders",
        "sparkle",
        "swords",
        "tab_next",
        "tab_prev",
        "terminal",
        "undo",
        "users",
        "volume",
        "volume_off",
        "wifi",
    ]
}

pub(super) fn default_key_groups() -> Vec<KeyGroup> {
    vec![
        KeyGroup {
            group: "Modifiers",
            keys: vec!["Ctrl", "Shift", "Alt", "Win", "RCtrl", "RShift", "RAlt"],
        },
        KeyGroup {
            group: "Navigation",
            keys: vec![
                "Tab", "Enter", "Esc", "Space", "Backspace", "Insert", "Delete", "Home", "End",
                "PageUp", "PageDown", "Left", "Up", "Right", "Down",
            ],
        },
        KeyGroup {
            group: "Function",
            keys: vec![
                "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13",
                "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
            ],
        },
        KeyGroup {
            group: "Symbols",
            keys: vec![
                ".", ",", "/", "`", "-", "=", ";", "'", "[", "]", "\\", "PrintScreen", "Pause",
            ],
        },
        KeyGroup {
            group: "Numpad",
            keys: vec![
                "Numpad0", "Numpad1", "Numpad2", "Numpad3", "Numpad4", "Numpad5", "Numpad6",
                "Numpad7", "Numpad8", "Numpad9",
            ],
        },
    ]
}
