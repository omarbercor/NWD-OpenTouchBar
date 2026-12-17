#[cfg(windows)]
mod com_policy;

#[cfg(test)]
mod tests;

use anyhow::{bail, Result};

use crate::actions::keys;
use crate::core::models::AudioOutputDevice;

#[cfg(not(windows))]
mod com_policy {
    use anyhow::Result;
    use crate::core::models::AudioOutputDevice;

    pub fn list_outputs() -> Result<Vec<AudioOutputDevice>> {
        Ok(Vec::new())
    }

    pub fn set_default_output(_device_id: &str) -> Result<()> {
        Ok(())
    }
}

/// Lists active Windows audio playback endpoints, marking the current default device.
pub fn list_audio_outputs() -> Result<Vec<AudioOutputDevice>> {
    com_policy::list_outputs()
}

/// Switches or opens the picker for Windows audio playback output devices.
pub fn execute_audio_output_action(
    operation: &str,
    devices: &[String],
    device: Option<&str>,
) -> Result<Option<AudioOutputDevice>> {
    match operation.trim().to_ascii_lowercase().as_str() {
        "open_picker" => {
            keys::send_shortcut(&["Win".to_string(), "Ctrl".to_string(), "V".to_string()])?;
            Ok(None)
        }
        "cycle" => {
            let outputs = com_policy::list_outputs()?;
            let Some(target) = resolve_next_output(&outputs, devices) else {
                bail!("no matching active audio playback device found to cycle");
            };
            com_policy::set_default_output(&target.id)?;
            Ok(Some(target.clone()))
        }
        "set" => {
            let query = device
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow::anyhow!("audio_output 'set' requires non-empty 'device'"))?;
            let outputs = com_policy::list_outputs()?;
            let Some(target) = resolve_target_output(&outputs, query) else {
                bail!("no active audio playback device matched '{query}'");
            };
            com_policy::set_default_output(&target.id)?;
            Ok(Some(target.clone()))
        }
        other => bail!("unsupported audio_output operation '{other}'"),
    }
}

/// Picks the next playback device from `outputs`, optionally restricted to `filter` patterns.
pub fn resolve_next_output<'a>(
    outputs: &'a [AudioOutputDevice],
    filter: &[String],
) -> Option<&'a AudioOutputDevice> {
    let candidates: Vec<&AudioOutputDevice> = if filter.is_empty() {
        outputs.iter().collect()
    } else {
        let mut selected = Vec::new();
        for pattern in filter {
            let trimmed = pattern.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(dev) = outputs
                .iter()
                .find(|d| device_matches(d, trimmed) && !selected.iter().any(|s: &&AudioOutputDevice| s.id == d.id))
            {
                selected.push(dev);
            }
        }
        selected
    };

    if candidates.is_empty() {
        return None;
    }

    match candidates.iter().position(|d| d.is_default) {
        Some(idx) => Some(candidates[(idx + 1) % candidates.len()]),
        None => Some(candidates[0]),
    }
}

/// Resolves a specific playback device by exact ID or case-insensitive name substring.
pub fn resolve_target_output<'a>(
    outputs: &'a [AudioOutputDevice],
    query: &str,
) -> Option<&'a AudioOutputDevice> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    outputs
        .iter()
        .find(|d| d.id == trimmed)
        .or_else(|| outputs.iter().find(|d| device_matches(d, trimmed)))
}

fn device_matches(device: &AudioOutputDevice, query: &str) -> bool {
    if device.id == query {
        return true;
    }
    device.name.to_ascii_lowercase().contains(&query.to_ascii_lowercase())
}
