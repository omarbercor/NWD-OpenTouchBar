pub mod audio;
pub mod audio_output;
mod dispatch;
pub mod keys;
pub mod mouse;
pub mod radio;
pub mod state;
pub mod system;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{bail, Result};

use crate::core::models::{ActionConfig, DeckItem, SystemAudioState};

/// Modular boundary implemented by every built-in action handler.
pub trait ActionPlugin: Send + Sync {
    fn kind(&self) -> &'static str;
    fn execute(&self, action: &ActionConfig) -> Result<()>;
}

/// Registry mapping `ActionConfig` kinds to plugin implementations.
#[derive(Default)]
pub struct ActionRegistry {
    plugins: HashMap<&'static str, Arc<dyn ActionPlugin>>,
}

impl ActionRegistry {
    /// Builds the default registry with all safe built-in Windows action plugins.
    pub fn with_builtins() -> Self {
        let mut reg = Self::default();
        dispatch::register_builtins(&mut reg);
        reg
    }

    pub fn register(&mut self, plugin: Arc<dyn ActionPlugin>) {
        self.plugins.insert(plugin.kind(), plugin);
    }

    /// Executes the action configured on a deck item.
    pub fn execute_item(&self, item: &DeckItem) -> Result<()> {
        let Some(action) = &item.action else {
            bail!("item '{}' has no action configured", item.id);
        };
        let kind = action_kind(action);
        let Some(plugin) = self.plugins.get(kind) else {
            bail!("action kind '{kind}' is not enabled");
        };
        plugin.execute(action)
    }

    /// Applies a continuous slider value to a named control, returning updated audio state if applicable.
    pub fn set_control_value(&self, control: &str, value: f32) -> Result<Option<SystemAudioState>> {
        match control.trim().to_ascii_lowercase().as_str() {
            "master_volume" => Ok(Some(audio::set_master_volume_pct(value)?)),
            other => bail!("unsupported slider control '{other}'"),
        }
    }
}

pub(crate) fn action_kind(action: &ActionConfig) -> &'static str {
    match action {
        ActionConfig::Shortcut { .. } => "shortcut",
        ActionConfig::Macro { .. } => "macro",
        ActionConfig::Audio { .. } => "audio",
        ActionConfig::TargetedShortcut { .. } => "targeted_shortcut",
        ActionConfig::Media { .. } => "media",
        ActionConfig::System { .. } => "system",
        ActionConfig::AudioOutput { .. } => "audio_output",
        ActionConfig::Display { .. } => "display",
        ActionConfig::LaunchApp { .. } => "launch_app",
        ActionConfig::Explorer { .. } => "explorer",
        ActionConfig::Power { .. } => "power",
        ActionConfig::Radio { .. } => "radio",
        ActionConfig::OpenUrl { .. } => "open_url",
        ActionConfig::Command { .. } => "command",
    }
}
