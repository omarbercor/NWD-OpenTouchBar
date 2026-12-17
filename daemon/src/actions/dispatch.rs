use std::sync::Arc;

use anyhow::{bail, Result};

use super::{audio, audio_output, keys, radio, system, ActionPlugin, ActionRegistry};
use crate::core::models::ActionConfig;

pub(super) fn register_builtins(reg: &mut ActionRegistry) {
    reg.register(Arc::new(ShortcutPlugin));
    reg.register(Arc::new(MacroPlugin));
    reg.register(Arc::new(MediaPlugin));
    reg.register(Arc::new(AudioPlugin));
    reg.register(Arc::new(AudioOutputPlugin));
    reg.register(Arc::new(DisplayPlugin));
    reg.register(Arc::new(LaunchAppPlugin));
    reg.register(Arc::new(ExplorerPlugin));
    reg.register(Arc::new(PowerPlugin));
    reg.register(Arc::new(RadioPlugin));
    reg.register(Arc::new(OpenUrlPlugin));
    reg.register(Arc::new(SystemPlugin));
}

macro_rules! action_plugin {
    ($name:ident, $kind:literal, $pat:pat => $body:expr) => {
        struct $name;
        impl ActionPlugin for $name {
            fn kind(&self) -> &'static str {
                $kind
            }
            fn execute(&self, action: &ActionConfig) -> Result<()> {
                match action {
                    $pat => $body,
                    _ => bail!(concat!("invalid payload for ", $kind, " plugin")),
                }
            }
        }
    };
}

action_plugin!(ShortcutPlugin, "shortcut", ActionConfig::Shortcut { keys } => keys::send_shortcut(keys));
action_plugin!(MacroPlugin, "macro", ActionConfig::Macro { steps } => keys::send_macro(steps));
action_plugin!(MediaPlugin, "media", ActionConfig::Media { operation } => keys::send_media(operation));
action_plugin!(
    AudioPlugin,
    "audio",
    ActionConfig::Audio { target, target_exe, operation } => {
        audio::execute_audio_action(target, target_exe.as_deref(), operation)?;
        Ok(())
    }
);
action_plugin!(
    SystemPlugin,
    "system",
    ActionConfig::System { operation, page } => system::execute_system_action(operation, page.as_deref())
);
action_plugin!(
    AudioOutputPlugin,
    "audio_output",
    ActionConfig::AudioOutput { operation, devices, device } => {
        audio_output::execute_audio_output_action(operation, devices, device.as_deref())?;
        Ok(())
    }
);
action_plugin!(DisplayPlugin, "display", ActionConfig::Display { mode, modes } => system::execute_display_action(mode, modes));
action_plugin!(
    LaunchAppPlugin,
    "launch_app",
    ActionConfig::LaunchApp { target, args, focus_if_running } => {
        system::execute_launch_app(target, args, *focus_if_running)
    }
);
action_plugin!(ExplorerPlugin, "explorer", ActionConfig::Explorer { path } => system::execute_explorer_action(path.as_deref()));
action_plugin!(PowerPlugin, "power", ActionConfig::Power { operation } => system::execute_power_action(operation));
action_plugin!(
    RadioPlugin,
    "radio",
    ActionConfig::Radio { target, operation } => {
        radio::execute_radio_action(target, operation)?;
        Ok(())
    }
);
action_plugin!(OpenUrlPlugin, "open_url", ActionConfig::OpenUrl { url } => system::execute_open_url(url));
