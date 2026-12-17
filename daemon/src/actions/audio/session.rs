use std::collections::HashMap;

use anyhow::{bail, Context, Result};
use windows::core::Interface;
use windows::Win32::Foundation::BOOL;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, AudioSessionStateActive, IAudioSessionControl2,
    IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

use super::platform::{endpoint_volume, read_state_inner, ComGuard};
use crate::core::models::SystemAudioState;
use crate::watcher::process_exe_name;

pub(super) fn execute_action(
    target: &str,
    target_exe: Option<&str>,
    operation: &str,
) -> Result<SystemAudioState> {
    let _com = ComGuard::enter()?;
    match target.trim().to_ascii_lowercase().as_str() {
        "master" => apply_endpoint_op(&endpoint_volume(eRender)?, operation)?,
        "mic" => apply_endpoint_op(&endpoint_volume(eCapture)?, operation)?,
        "process" => {
            let exe = target_exe.context("process audio action requires target_exe")?;
            apply_process_op(exe, operation)?;
        }
        other => bail!("unsupported audio target '{other}'"),
    }
    read_state_inner()
}

fn apply_endpoint_op(ep: &IAudioEndpointVolume, operation: &str) -> Result<()> {
    match operation.trim().to_ascii_lowercase().as_str() {
        "toggle_mute" => {
            let current = unsafe { ep.GetMute()? }.as_bool();
            unsafe { ep.SetMute(BOOL::from(!current), std::ptr::null())? };
        }
        "mute" => unsafe { ep.SetMute(BOOL::from(true), std::ptr::null())? },
        "unmute" => unsafe { ep.SetMute(BOOL::from(false), std::ptr::null())? },
        "volume_up" => {
            let current = unsafe { ep.GetMasterVolumeLevelScalar()? };
            let next = (current + 0.05).clamp(0.0, 1.0);
            unsafe { ep.SetMasterVolumeLevelScalar(next, std::ptr::null())? };
        }
        "volume_down" => {
            let current = unsafe { ep.GetMasterVolumeLevelScalar()? };
            let next = (current - 0.05).clamp(0.0, 1.0);
            unsafe { ep.SetMasterVolumeLevelScalar(next, std::ptr::null())? };
        }
        other => bail!("unsupported audio operation '{other}'"),
    }
    Ok(())
}

fn apply_process_op(target_exe: &str, operation: &str) -> Result<()> {
    let wanted = target_exe.trim().to_ascii_lowercase();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let mgr: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = mgr.GetSessionEnumerator()?;
        let count = sessions.GetCount()?;
        let mut matched = false;

        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else { continue };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
            let Ok(pid) = ctrl2.GetProcessId() else { continue };
            let Some(exe) = process_exe_name(pid) else { continue };
            if exe.to_ascii_lowercase() != wanted {
                continue;
            }
            let Ok(simple) = ctrl.cast::<ISimpleAudioVolume>() else { continue };
            match operation.trim().to_ascii_lowercase().as_str() {
                "toggle_mute" => {
                    let current = simple.GetMute()?.as_bool();
                    simple.SetMute(BOOL::from(!current), std::ptr::null())?;
                }
                "mute" => simple.SetMute(BOOL::from(true), std::ptr::null())?,
                "unmute" => simple.SetMute(BOOL::from(false), std::ptr::null())?,
                other => bail!("unsupported process audio operation '{other}'"),
            }
            matched = true;
        }

        if !matched {
            bail!("no active audio session found for '{target_exe}'");
        }
    }
    Ok(())
}

pub(super) fn read_app_audio_states() -> HashMap<String, (bool, bool)> {
    let mut states: HashMap<String, (bool, bool)> = HashMap::new();
    let Ok(_com) = ComGuard::enter() else {
        return states;
    };
    unsafe {
        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return states;
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return states;
        };
        let Ok(mgr): Result<IAudioSessionManager2, _> = device.Activate(CLSCTX_ALL, None) else {
            return states;
        };
        let Ok(sessions) = mgr.GetSessionEnumerator() else {
            return states;
        };
        let count = sessions.GetCount().unwrap_or(0);

        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else { continue };
            if ctrl.GetState() != Ok(AudioSessionStateActive) {
                continue;
            }
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
            let Ok(pid) = ctrl2.GetProcessId() else { continue };
            let Some(exe) = process_exe_name(pid) else { continue };
            let key = exe.to_ascii_lowercase();
            let muted = ctrl
                .cast::<ISimpleAudioVolume>()
                .ok()
                .and_then(|v| v.GetMute().ok())
                .map(|b| b.as_bool())
                .unwrap_or(false);
            states
                .entry(key)
                .and_modify(|(_, any_muted)| *any_muted |= muted)
                .or_insert((true, muted));
        }
    }
    states
}
