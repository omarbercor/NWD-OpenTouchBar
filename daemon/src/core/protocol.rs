use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::models::{ItemState, OpenWindow, Profile, TelemetrySeverity};

/// Current WebSocket wire protocol version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Key event phase reported when a tablet item is pressed or released.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TriggerEvent {
    #[default]
    Tap,
    Down,
    Up,
}

/// Messages sent from the Android client to the Windows daemon.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientMessage {
    Hello {
        protocol_version: u32,
        token: String,
        device_id: String,
        device_model: String,
        android_sdk: u32,
        screen: String,
    },
    RequestProfile {
        profile_id: String,
    },
    TriggerAction {
        profile_id: String,
        item_id: String,
        #[serde(default)]
        event: TriggerEvent,
    },
    SetValue {
        profile_id: String,
        item_id: String,
        value: f32,
    },
    FocusWindow {
        hwnd: u64,
    },
    CloseWindow {
        hwnd: u64,
    },
    ToggleAppMute {
        exe_name: String,
    },
    MouseMove {
        dx: i32,
        dy: i32,
    },
    MouseButton {
        button: String,
        #[serde(default)]
        event: TriggerEvent,
    },
    MouseScroll {
        #[serde(default)]
        dx: i32,
        #[serde(default)]
        dy: i32,
    },
    TextInput {
        text: String,
    },
    KeyInput {
        key: String,
        #[serde(default)]
        modifiers: Vec<String>,
    },
    DeviceStatus {
        battery_pct: u8,
        battery_temp_c: f32,
        is_charging: bool,
    },
}

/// Profile entry in a manifest sync message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManifestEntry {
    pub id: String,
    pub hash: String,
}

/// Asset entry in a manifest sync message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetManifestEntry {
    pub filename: String,
    pub hash: String,
}

/// Messages sent from the Windows daemon to the Android client.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServerMessage {
    HelloAck {
        protocol_version: u32,
        device_id: String,
    },
    Error {
        code: String,
        message: String,
    },
    SyncManifest {
        profiles: Vec<ManifestEntry>,
        assets: Vec<AssetManifestEntry>,
    },
    ProfileData {
        profile: Box<Profile>,
    },
    SwitchProfile {
        profile_id: String,
        profile_name: String,
        active_exe: String,
        window_title: String,
    },
    ActionAck {
        item_id: String,
        ok: bool,
    },
    Telemetry {
        metrics: BTreeMap<String, f64>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        levels: BTreeMap<String, TelemetrySeverity>,
    },
    SystemState {
        master_volume_pct: u8,
        master_muted: bool,
        mic_muted: bool,
    },
    OpenWindows {
        windows: Vec<OpenWindow>,
    },
    ItemStates {
        states: BTreeMap<String, ItemState>,
    },
    PowerState {
        state: String,
        #[serde(default)]
        idle_mode: Option<String>,
    },
    MediaState {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        artist: Option<String>,
        playing: bool,
    },
}

#[cfg(test)]
#[path = "protocol_tests.rs"]
mod tests;
