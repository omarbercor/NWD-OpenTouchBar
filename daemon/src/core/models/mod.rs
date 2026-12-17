mod actions;
mod live;
mod presets;
mod profile;
mod settings;

pub use actions::{ActionConfig, AudioOutputDevice, MacroStep};
pub use presets::{apply_preset_if_configured, builtin_presets, PresetCatalogEntry};
pub use live::{
    ActiveContext, ActiveStyleConfig, ConnectedDevice, HostPowerState, ItemFeedbackConfig,
    ItemState, ItemVisualState, LiveSystemSnapshot, OpenWindow, SystemAudioState,
    TelemetrySeverity, TelemetrySnapshot,
};
pub use profile::{
    BackgroundMode, DeckItem, DeckItemType, GridConfig, IconSpec, IdleModeConfig, Profile,
    SidebarConfig, ThemeConfig,
};
pub use settings::{
    resolve_effective_profile, GlobalDefaults, MetricThreshold, TelemetryThresholds,
};
