use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::actions::ActionConfig;
use super::live::TelemetrySeverity;
use super::presets::apply_preset_if_configured;
use super::profile::{
    default_background_color, default_corner_shape, default_overlay_opacity, BackgroundMode,
    DeckItem, DeckItemType, IconSpec, Profile, SidebarConfig,
};

/// Configurable warning and danger thresholds for a single telemetry metric.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct MetricThreshold {
    pub warn: f64,
    pub danger: f64,
}

impl MetricThreshold {
    pub fn evaluate(self, value: f64) -> TelemetrySeverity {
        if value >= self.danger {
            TelemetrySeverity::Danger
        } else if value >= self.warn {
            TelemetrySeverity::Warn
        } else {
            TelemetrySeverity::Normal
        }
    }

    pub fn is_valid(self) -> bool {
        self.warn.is_finite() && self.danger.is_finite() && self.warn >= 0.0 && self.warn <= self.danger
    }
}

const fn default_cpu_threshold() -> MetricThreshold { MetricThreshold { warn: 75.0, danger: 90.0 } }
const fn default_ram_threshold() -> MetricThreshold { MetricThreshold { warn: 80.0, danger: 92.0 } }
const fn default_gpu_temp_threshold() -> MetricThreshold { MetricThreshold { warn: 65.0, danger: 80.0 } }
const fn default_gpu_util_threshold() -> MetricThreshold { MetricThreshold { warn: 85.0, danger: 96.0 } }

/// User-configurable telemetry alert ranges persisted in `config.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TelemetryThresholds {
    #[serde(default = "default_cpu_threshold")]
    pub cpu_percent: MetricThreshold,
    #[serde(default = "default_ram_threshold")]
    pub ram_percent: MetricThreshold,
    #[serde(default = "default_gpu_temp_threshold")]
    pub gpu_temp_c: MetricThreshold,
    #[serde(default = "default_gpu_util_threshold")]
    pub gpu_percent: MetricThreshold,
}

impl Default for TelemetryThresholds {
    fn default() -> Self {
        Self {
            cpu_percent: default_cpu_threshold(),
            ram_percent: default_ram_threshold(),
            gpu_temp_c: default_gpu_temp_threshold(),
            gpu_percent: default_gpu_util_threshold(),
        }
    }
}

impl TelemetryThresholds {
    pub fn is_valid(&self) -> bool {
        self.cpu_percent.is_valid()
            && self.ram_percent.is_valid()
            && self.gpu_temp_c.is_valid()
            && self.gpu_percent.is_valid()
    }

    pub fn evaluate_metrics(&self, metrics: &BTreeMap<String, f64>) -> BTreeMap<String, TelemetrySeverity> {
        let mut levels = BTreeMap::new();
        for (key, value) in metrics {
            let threshold = match key.as_str() {
                "cpu_percent" => Some(self.cpu_percent),
                "ram_percent" => Some(self.ram_percent),
                "gpu_temp_c" => Some(self.gpu_temp_c),
                "gpu_percent" => Some(self.gpu_percent),
                _ => None,
            };
            if let Some(t) = threshold {
                levels.insert(key.clone(), t.evaluate(*value));
            }
        }
        levels
    }
}

/// Global appearance and default sidebar settings persisted in `config.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GlobalDefaults {
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    #[serde(default = "default_corner_shape")]
    pub corner_shape: String,
    #[serde(default)]
    pub background_mode: BackgroundMode,
    #[serde(default = "default_background_color")]
    pub background_color: String,
    #[serde(default = "default_overlay_opacity")]
    pub overlay_opacity: f32,
    #[serde(default = "default_global_sidebar")]
    pub default_sidebar: SidebarConfig,
}

fn default_accent_color() -> String { "#FF5A1F".to_string() }

fn sidebar_item(
    id: &str,
    row: u16,
    item_type: DeckItemType,
    label: &str,
    icon: Option<IconSpec>,
    action: Option<ActionConfig>,
    control: Option<&str>,
) -> DeckItem {
    DeckItem {
        id: id.to_string(),
        preset: None,
        page: 0,
        row,
        col: 0,
        row_span: 1,
        col_span: 1,
        item_type,
        label: Some(label.to_string()),
        icon,
        icon_hash: None,
        action,
        feedback: None,
        metrics: Vec::new(),
        control: control.map(str::to_string),
        min: control.map(|_| 0),
        max: control.map(|_| 100),
    }
}

fn sidebar_icon(name: &str, active_name: Option<&str>) -> Option<IconSpec> {
    Some(IconSpec::Detailed {
        name: Some(name.to_string()),
        active_name: active_name.map(str::to_string),
        asset: None,
        show_label: false,
        use_app_icon: None,
    })
}

fn default_global_sidebar() -> SidebarConfig {
    let audio = |target: &str| ActionConfig::Audio {
        target: target.to_string(),
        target_exe: None,
        operation: "toggle_mute".to_string(),
    };
    let lock = ActionConfig::System { operation: "lock_workstation".to_string(), page: None };
    SidebarConfig {
        visible: true,
        items: vec![
            sidebar_item("btn_side_mute_mic", 0, DeckItemType::Button, "MUTE MIC", sidebar_icon("mic", Some("mic_off")), Some(audio("mic")), None),
            sidebar_item("btn_side_mute_audio", 1, DeckItemType::Button, "MUTE AUDIO", sidebar_icon("volume", Some("volume_off")), Some(audio("master")), None),
            sidebar_item("slider_side_vol", 2, DeckItemType::Slider, "VOL", None, None, Some("master_volume")),
            sidebar_item("btn_side_lock", 3, DeckItemType::Button, "LOCK PC", sidebar_icon("lock", None), Some(lock), None),
        ],
    }
}

impl Default for GlobalDefaults {
    fn default() -> Self {
        Self {
            accent_color: default_accent_color(),
            corner_shape: default_corner_shape(),
            background_mode: BackgroundMode::default(),
            background_color: default_background_color(),
            overlay_opacity: default_overlay_opacity(),
            default_sidebar: default_global_sidebar(),
        }
    }
}

/// Resolves the effective profile sent to tablets by applying global sidebar inheritance and presets.
pub fn resolve_effective_profile(profile: &Profile, globals: &GlobalDefaults) -> Profile {
    let mut resolved = profile.clone();
    let accent_key = resolved.theme.accent_color.trim().to_ascii_lowercase();
    if resolved.theme.inherit_global_accent
        || accent_key.is_empty()
        || accent_key == "global"
        || accent_key == "default"
    {
        resolved.theme.accent_color = globals.accent_color.clone();
    }
    if resolved.inherit_global_sidebar {
        resolved.sidebar = Some(globals.default_sidebar.clone());
    }
    for item in &mut resolved.items {
        apply_preset_if_configured(item);
    }
    if let Some(sidebar) = &mut resolved.sidebar {
        for item in &mut sidebar.items {
            apply_preset_if_configured(item);
        }
    }
    resolved
}
