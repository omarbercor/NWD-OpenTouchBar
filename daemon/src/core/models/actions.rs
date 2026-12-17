use serde::{Deserialize, Serialize};

use super::profile::default_true;

fn default_toggle() -> String {
    "toggle".to_string()
}

/// Action payload attached to a deck button.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ActionConfig {
    Shortcut {
        keys: Vec<String>,
    },
    Macro {
        steps: Vec<MacroStep>,
    },
    Audio {
        target: String,
        #[serde(default)]
        target_exe: Option<String>,
        operation: String,
    },
    TargetedShortcut {
        target_exe: String,
        keys: Vec<String>,
    },
    Media {
        operation: String,
    },
    System {
        operation: String,
        #[serde(default)]
        page: Option<String>,
    },
    AudioOutput {
        operation: String,
        #[serde(default)]
        devices: Vec<String>,
        #[serde(default)]
        device: Option<String>,
    },
    Display {
        mode: String,
        #[serde(default)]
        modes: Vec<String>,
    },
    LaunchApp {
        target: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default = "default_true")]
        focus_if_running: bool,
    },
    Explorer {
        #[serde(default)]
        path: Option<String>,
    },
    Power {
        operation: String,
    },
    Radio {
        target: String,
        #[serde(default = "default_toggle")]
        operation: String,
    },
    OpenUrl {
        url: String,
    },
    Command {
        program: String,
        #[serde(default)]
        args: Vec<String>,
    },
}

/// Active Windows audio playback endpoint discoverable by Web Studio.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// Single step inside a timed scan-code macro.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MacroStep {
    pub key: String,
    pub event: String,
    #[serde(default)]
    pub delay_ms: u64,
}
