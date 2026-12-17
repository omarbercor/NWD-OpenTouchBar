use serde::Serialize;

use super::actions::ActionConfig;
use super::profile::{DeckItem, IconSpec};

/// Standardized built-in Windows/media action component usable by Studio and profiles.
#[derive(Debug, Clone, Serialize)]
pub struct PresetCatalogEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub icon_name: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_icon_name: Option<&'static str>,
    pub action: ActionConfig,
}

fn entry(
    id: &'static str,
    label: &'static str,
    category: &'static str,
    description: &'static str,
    icon_name: &'static str,
    active_icon_name: Option<&'static str>,
    action: ActionConfig,
) -> PresetCatalogEntry {
    PresetCatalogEntry { id, label, category, description, icon_name, active_icon_name, action }
}

fn sys(op: &str) -> ActionConfig {
    ActionConfig::System { operation: op.to_string(), page: None }
}

fn media(op: &str) -> ActionConfig {
    ActionConfig::Media { operation: op.to_string() }
}

fn audio(target: &str) -> ActionConfig {
    ActionConfig::Audio { target: target.to_string(), target_exe: None, operation: "toggle_mute".to_string() }
}

fn radio(target: &str) -> ActionConfig {
    ActionConfig::Radio { target: target.to_string(), operation: "toggle".to_string() }
}

/// Returns the 24 official built-in Windows and media action presets.
pub fn builtin_presets() -> Vec<PresetCatalogEntry> {
    vec![
        entry("win_audio_output", "AUDIO OUT", "Audio & Media", "Cycle audio outputs and show active device subtitle.", "audio_switch", None,
            ActionConfig::AudioOutput { operation: "cycle".to_string(), devices: Vec::new(), device: None }),
        entry("win_mute_audio", "MUTE AUDIO", "Audio & Media", "Toggle master Windows audio mute.", "volume", Some("volume_off"), audio("master")),
        entry("win_mute_mic", "MUTE MIC", "Audio & Media", "Toggle default microphone mute.", "mic", Some("mic_off"), audio("mic")),
        entry("win_play_pause", "PLAY / PAUSE", "Audio & Media", "Play or pause active media session.", "play_pause", None, media("play_pause")),
        entry("win_media_next", "NEXT", "Audio & Media", "Skip to next media track.", "next", None, media("next")),
        entry("win_media_prev", "PREV", "Audio & Media", "Return to previous media track.", "prev", None, media("prev")),

        entry("win_task_manager", "TASK MGR", "Windows & Apps", "Open Windows Task Manager (Ctrl+Shift+Esc).", "activity", None, sys("task_manager")),
        entry("win_explorer", "EXPLORER", "Windows & Apps", "Open Windows File Explorer.", "folder", None, ActionConfig::Explorer { path: None }),
        entry("win_settings", "SETTINGS", "Windows & Apps", "Open Windows Settings.", "settings", None, sys("open_settings")),
        entry("win_snip", "SNIP", "Windows & Apps", "Open Windows Snipping Tool (Win+Shift+S).", "screenshot", None, sys("snip")),
        entry("win_task_view", "TASK VIEW", "Windows & Apps", "Open Windows Task View (Win+Tab).", "grid", None, sys("task_view")),
        entry("win_search", "SEARCH", "Windows & Apps", "Open Windows Search (Win+S).", "search", None, sys("search")),
        entry("win_display_project", "PROJECT", "Windows & Apps", "Cycle directly between display modes (Extend, PC Only, Second Only, Duplicate).", "project", None, ActionConfig::Display { mode: "cycle".to_string(), modes: Vec::new() }),
        entry("win_clipboard", "CLIPBOARD", "Windows & Apps", "Open Windows Clipboard History (Win+V).", "clipboard", None, sys("clipboard_history")),
        entry("win_emoji", "EMOJI", "Windows & Apps", "Open Windows Emoji Picker (Win+.).", "sparkle", None, sys("emoji_picker")),
        entry("win_voice_typing", "VOICE", "Windows & Apps", "Toggle Windows Voice Typing (Win+H).", "mic", None, sys("voice_typing")),
        entry("win_show_desktop", "DESKTOP", "Windows & Apps", "Show or restore Windows Desktop (Win+D).", "monitor", None, sys("show_desktop")),
        entry("win_desktop_prev", "DESK PREV", "Windows & Apps", "Switch to previous Virtual Desktop.", "arrow_left", None, sys("desktop_prev")),
        entry("win_desktop_next", "DESK NEXT", "Windows & Apps", "Switch to next Virtual Desktop.", "arrow_right", None, sys("desktop_next")),
        entry("win_desktop_new", "NEW DESK", "Windows & Apps", "Create a new Virtual Desktop.", "plus", None, sys("desktop_new")),

        entry("win_bluetooth", "BLUETOOTH", "System & Power", "Toggle Windows Bluetooth radio.", "bluetooth", None, radio("bluetooth")),
        entry("win_wifi", "WI-FI", "System & Power", "Toggle Windows Wi-Fi radio.", "wifi", None, radio("wifi")),
        entry("win_lock", "LOCK PC", "System & Power", "Lock Windows workstation immediately.", "lock", None, sys("lock_workstation")),
        entry("win_sleep", "SLEEP", "System & Power", "Put PC to sleep.", "moon", None, ActionConfig::Power { operation: "sleep".to_string() }),

        entry("browser_back", "BACK", "Browser & Web", "Navigate back (automatically hides when page has no back history).", "arrow_left", None, sys("browser_back")),
        entry("browser_forward", "FORWARD", "Browser & Web", "Navigate forward (automatically hides when page has no forward history).", "arrow_right", None, sys("browser_forward")),
        entry("browser_incognito", "INCOGNITO", "Browser & Web", "Open a new Private / Incognito browser window.", "eye_off", None, sys("browser_incognito")),
        entry("browser_open_url", "OPEN URL", "Browser & Web", "Open a URL in a new tab and extract its site icon on first visit.", "globe", None, ActionConfig::OpenUrl { url: "https://".to_string() }),
    ]
}

/// Applies the canonical action, default label, and default icon for a configured `preset` ID.
pub fn apply_preset_if_configured(item: &mut DeckItem) {
    let Some(preset_id) = item.preset.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    let Some(found) = builtin_presets().into_iter().find(|p| p.id == preset_id) else {
        return;
    };

    item.action = Some(merge_preset_action(found.action, item.action.take()));
    if item.label.as_deref().map(str::trim).is_none_or(str::is_empty) {
        item.label = Some(found.label.to_string());
    }
    if item.icon.is_none() {
        item.icon = Some(IconSpec::Detailed {
            name: Some(found.icon_name.to_string()),
            active_name: found.active_icon_name.map(str::to_string),
            asset: None,
            show_label: true,
            use_app_icon: None,
        });
    }
}

fn merge_preset_action(template: ActionConfig, existing: Option<ActionConfig>) -> ActionConfig {
    match (template, existing) {
        (ActionConfig::OpenUrl { url: _default_url }, Some(ActionConfig::OpenUrl { url }))
            if !url.trim().is_empty() =>
        {
            ActionConfig::OpenUrl { url }
        }
        (ActionConfig::OpenUrl { url }, _) => ActionConfig::OpenUrl { url },
        (
            ActionConfig::AudioOutput { operation, devices: _, device: _ },
            Some(ActionConfig::AudioOutput { devices, device, .. }),
        ) => ActionConfig::AudioOutput { operation, devices, device },
        (
            ActionConfig::Display { mode, modes: _ },
            Some(ActionConfig::Display { modes, .. }),
        ) => ActionConfig::Display { mode, modes },
        (tpl, _) => tpl,
    }
}
