use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Live active desktop application and resolved profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveContext {
    pub exe_name: String,
    pub window_title: String,
    pub profile_id: String,
    pub profile_name: String,
}

impl Default for ActiveContext {
    fn default() -> Self {
        Self {
            exe_name: String::new(),
            window_title: String::new(),
            profile_id: "default".to_string(),
            profile_name: "Desktop Default".to_string(),
        }
    }
}

/// State of an authenticated tablet connected to the daemon.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectedDevice {
    pub device_id: String,
    pub device_model: String,
    pub android_sdk: u32,
    pub screen: String,
    pub battery_pct: Option<u8>,
    pub battery_temp_c: Option<f32>,
    pub is_charging: Option<bool>,
}

/// Live Windows audio state mirrored to connected tablets.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemAudioState {
    pub master_volume_pct: u8,
    pub master_muted: bool,
    pub mic_muted: bool,
}

impl Default for SystemAudioState {
    fn default() -> Self {
        Self {
            master_volume_pct: 50,
            master_muted: false,
            mic_muted: false,
        }
    }
}

/// Visible top-level Windows application window shown as a switchable tablet tab.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OpenWindow {
    pub hwnd: u64,
    pub exe_name: String,
    pub title: String,
    pub is_active: bool,
    #[serde(default)]
    pub icon_asset: Option<String>,
    #[serde(default)]
    pub icon_hash: Option<String>,
    #[serde(default)]
    pub has_audio: bool,
    #[serde(default)]
    pub audio_muted: bool,
}

/// Visual state tier rendered on a tablet button tile.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ItemVisualState {
    #[default]
    Normal,
    SubtleActive,
    Active,
    Danger,
    Disabled,
    Hidden,
}

/// User-configurable active/pressed visual feedback style for a deck item.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActiveStyleConfig {
    #[default]
    None,
    Subtle,
    Accent,
    Danger,
}

/// Optional per-item live feedback overrides persisted in profile JSON.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ItemFeedbackConfig {
    #[serde(default)]
    pub active_state: Option<ActiveStyleConfig>,
    #[serde(default)]
    pub show_subtitle: Option<bool>,
}

/// Dynamic per-item UI state pushed from daemon to connected tablets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ItemState {
    #[serde(default)]
    pub state: ItemVisualState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_override: Option<String>,
}

/// Polled Windows system state snapshot used to resolve button states.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveSystemSnapshot {
    pub default_audio_output: Option<String>,
    pub media_playing: Option<bool>,
    pub media_title: Option<String>,
    pub media_artist: Option<String>,
    pub display_mode: Option<String>,
    pub wifi_on: Option<bool>,
    pub bluetooth_on: Option<bool>,
    pub browser_can_back: Option<bool>,
    pub browser_can_forward: Option<bool>,
}

/// Visual severity tier for a live telemetry reading.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TelemetrySeverity {
    #[default]
    Normal,
    Warn,
    Danger,
}

/// Live telemetry metrics and resolved threshold severities.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct TelemetrySnapshot {
    pub metrics: BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub levels: BTreeMap<String, TelemetrySeverity>,
}

/// Host Windows session and power state synced to connected tablets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HostPowerState {
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_mode: Option<String>,
}

impl Default for HostPowerState {
    fn default() -> Self {
        Self::active()
    }
}

impl HostPowerState {
    pub fn active() -> Self {
        Self { state: "active".to_string(), idle_mode: None }
    }

    pub fn locked() -> Self {
        Self { state: "locked".to_string(), idle_mode: Some("wallpaper_lock".to_string()) }
    }

    pub fn display_off() -> Self {
        Self { state: "display_off".to_string(), idle_mode: Some("blackout".to_string()) }
    }

    pub fn suspending() -> Self {
        Self { state: "suspending".to_string(), idle_mode: Some("suspending".to_string()) }
    }

    pub fn hibernating() -> Self {
        Self { state: "hibernating".to_string(), idle_mode: Some("hibernating".to_string()) }
    }

    pub fn restarting() -> Self {
        Self { state: "restarting".to_string(), idle_mode: Some("restarting".to_string()) }
    }

    pub fn shutting_down() -> Self {
        Self { state: "shutting_down".to_string(), idle_mode: Some("shutting_down".to_string()) }
    }

    pub fn suspended() -> Self {
        Self { state: "suspended".to_string(), idle_mode: Some("suspending".to_string()) }
    }

    pub fn shutdown() -> Self {
        Self { state: "shutdown".to_string(), idle_mode: Some("shutdown".to_string()) }
    }

    pub fn is_power_transition(&self) -> bool {
        matches!(
            self.state.as_str(),
            "suspending" | "hibernating" | "restarting" | "shutting_down"
        )
    }
}
