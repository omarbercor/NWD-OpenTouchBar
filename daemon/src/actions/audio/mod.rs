#[cfg(windows)]
mod session;

use std::collections::HashMap;

use anyhow::Result;

use crate::core::models::SystemAudioState;

/// Reads the current master volume/mute and default microphone mute state.
pub fn read_system_audio_state() -> SystemAudioState {
    platform::read_state().unwrap_or_default()
}

/// Sets the Windows master audio volume percentage (`0.0..=100.0`).
pub fn set_master_volume_pct(pct: f32) -> Result<SystemAudioState> {
    platform::set_master_volume_pct(pct)
}

/// Executes an audio action against `master`, `mic`, or a named `process` `.exe`.
pub fn execute_audio_action(
    target: &str,
    target_exe: Option<&str>,
    operation: &str,
) -> Result<SystemAudioState> {
    platform::execute_action(target, target_exe, operation)
}

/// Returns active audio playback/mute state `(has_audio, audio_muted)` keyed by lowercase `.exe`.
pub fn read_app_audio_states() -> HashMap<String, (bool, bool)> {
    platform::read_app_audio_states()
}

#[cfg(windows)]
mod platform {
    use anyhow::{Context, Result};
    use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eCapture, eConsole, eRender, EDataFlow, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    use super::session;
    use crate::core::models::SystemAudioState;

    pub(super) struct ComGuard {
        should_uninit: bool,
    }

    impl ComGuard {
        pub fn enter() -> Result<Self> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == S_OK || hr == S_FALSE {
                return Ok(Self { should_uninit: true });
            }
            if hr == RPC_E_CHANGED_MODE {
                return Ok(Self { should_uninit: false });
            }
            hr.ok().context("CoInitializeEx failed")?;
            Ok(Self { should_uninit: false })
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    pub(super) fn endpoint_volume(flow: EDataFlow) -> Result<IAudioEndpointVolume> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .context("CoCreateInstance(MMDeviceEnumerator)")?;
            let device = enumerator
                .GetDefaultAudioEndpoint(flow, eConsole)
                .context("GetDefaultAudioEndpoint")?;
            device
                .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
                .context("Activate(IAudioEndpointVolume)")
        }
    }

    pub(super) fn read_state_inner() -> Result<SystemAudioState> {
        let render = endpoint_volume(eRender)?;
        let scalar = unsafe { render.GetMasterVolumeLevelScalar()? };
        let master_muted = unsafe { render.GetMute()? }.as_bool();
        let mic_muted = endpoint_volume(eCapture)
            .ok()
            .and_then(|cap| unsafe { cap.GetMute().ok() })
            .map(|b| b.as_bool())
            .unwrap_or(false);

        Ok(SystemAudioState {
            master_volume_pct: (scalar.clamp(0.0, 1.0) * 100.0).round() as u8,
            master_muted,
            mic_muted,
        })
    }

    pub fn read_state() -> Result<SystemAudioState> {
        let _com = ComGuard::enter()?;
        read_state_inner()
    }

    pub fn set_master_volume_pct(pct: f32) -> Result<SystemAudioState> {
        let _com = ComGuard::enter()?;
        let render = endpoint_volume(eRender)?;
        let scalar = (pct / 100.0).clamp(0.0, 1.0);
        unsafe { render.SetMasterVolumeLevelScalar(scalar, std::ptr::null())? };
        read_state_inner()
    }

    pub fn execute_action(
        target: &str,
        target_exe: Option<&str>,
        operation: &str,
    ) -> Result<SystemAudioState> {
        session::execute_action(target, target_exe, operation)
    }

    pub fn read_app_audio_states() -> std::collections::HashMap<String, (bool, bool)> {
        session::read_app_audio_states()
    }
}

#[cfg(not(windows))]
mod platform {
    use anyhow::Result;
    use crate::core::models::SystemAudioState;

    pub fn read_state() -> Result<SystemAudioState> {
        Ok(SystemAudioState::default())
    }

    pub fn set_master_volume_pct(pct: f32) -> Result<SystemAudioState> {
        Ok(SystemAudioState {
            master_volume_pct: pct.clamp(0.0, 100.0).round() as u8,
            ..SystemAudioState::default()
        })
    }

    pub fn execute_action(
        _target: &str,
        _target_exe: Option<&str>,
        _operation: &str,
    ) -> Result<SystemAudioState> {
        Ok(SystemAudioState::default())
    }

    pub fn read_app_audio_states() -> std::collections::HashMap<String, (bool, bool)> {
        std::collections::HashMap::new()
    }
}
