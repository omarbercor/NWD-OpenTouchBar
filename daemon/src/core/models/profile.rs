use serde::{Deserialize, Serialize};

use super::actions::ActionConfig;
use super::live::ItemFeedbackConfig;

/// Canonical profile definition loaded from JSON.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub target_exe: Option<String>,
    #[serde(default)]
    pub target_exes: Vec<String>,
    pub grid: GridConfig,
    #[serde(default = "default_true")]
    pub inherit_global_sidebar: bool,
    #[serde(default)]
    pub sidebar: Option<SidebarConfig>,
    #[serde(default)]
    pub idle_mode: Option<IdleModeConfig>,
    pub theme: ThemeConfig,
    #[serde(default)]
    pub items: Vec<DeckItem>,
}

/// Right-hand vertical control strip configuration for a profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SidebarConfig {
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub items: Vec<DeckItem>,
}

pub(super) const fn default_true() -> bool {
    true
}

/// Grid layout configuration for a tablet profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GridConfig {
    pub rows: u16,
    pub cols: u16,
    #[serde(default = "default_gap_px")]
    pub gap_px: u16,
}

const fn default_gap_px() -> u16 {
    12
}

/// Idle screensaver configuration for a profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IdleModeConfig {
    pub renderer: String,
    pub after_seconds: u64,
}

/// Background rendering mode for a profile theme.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundMode {
    Solid,
    Image,
    #[default]
    DesktopWallpaper,
}

/// Visual theme configuration for a profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThemeConfig {
    #[serde(default)]
    pub background_mode: BackgroundMode,
    #[serde(default = "default_background_color")]
    pub background_color: String,
    #[serde(default)]
    pub background_asset: Option<String>,
    #[serde(default)]
    pub background_hash: Option<String>,
    #[serde(default = "default_overlay_opacity")]
    pub overlay_opacity: f32,
    #[serde(default)]
    pub inherit_global_accent: bool,
    pub accent_color: String,
    #[serde(default = "default_corner_shape")]
    pub corner_shape: String,
    #[serde(default = "default_font_style")]
    pub font_style: String,
}

pub(super) fn default_background_color() -> String {
    "#111214".to_string()
}

pub(super) const fn default_overlay_opacity() -> f32 {
    0.55
}

pub(super) fn default_corner_shape() -> String {
    "squircle".to_string()
}

fn default_font_style() -> String {
    "monospace".to_string()
}

/// Structured or legacy string icon configuration for a deck item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum IconSpec {
    Simple(String),
    Detailed {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        active_name: Option<String>,
        #[serde(default)]
        asset: Option<String>,
        #[serde(default = "default_show_label")]
        show_label: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        use_app_icon: Option<bool>,
    },
}

const fn default_show_label() -> bool {
    true
}

/// A button, slider, or telemetry widget rendered on the tablet grid.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeckItem {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(default)]
    pub page: u16,
    pub row: u16,
    pub col: u16,
    #[serde(default = "default_span")]
    pub row_span: u16,
    #[serde(default = "default_span")]
    pub col_span: u16,
    #[serde(rename = "type")]
    pub item_type: DeckItemType,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub icon: Option<IconSpec>,
    #[serde(default)]
    pub icon_hash: Option<String>,
    #[serde(default)]
    pub action: Option<ActionConfig>,
    #[serde(default)]
    pub feedback: Option<ItemFeedbackConfig>,
    #[serde(default)]
    pub metrics: Vec<String>,
    #[serde(default)]
    pub control: Option<String>,
    #[serde(default)]
    pub min: Option<i32>,
    #[serde(default)]
    pub max: Option<i32>,
}

const fn default_span() -> u16 {
    1
}

/// Supported deck item categories.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeckItemType {
    Button,
    Slider,
    Telemetry,
}
