use super::browser_nav::read_browser_nav_state;
use crate::actions::audio_output::list_audio_outputs;
use crate::actions::radio::read_radio_states;
use crate::core::models::LiveSystemSnapshot;

/// Reads live Windows playback device, SMTC media, display topology, optional radios, and browser nav.
pub fn read_live_snapshot(include_radios: bool, browser_nav_exe: Option<&str>) -> LiveSystemSnapshot {
    let default_audio_output = list_audio_outputs()
        .ok()
        .and_then(|list| list.into_iter().find(|d| d.is_default).map(|d| d.name));
    let (media_playing, media_title, media_artist) = os::read_media_session();
    let display_mode = os::read_display_topology();
    let (wifi_on, bluetooth_on) = if include_radios { read_radio_states() } else { (None, None) };
    let (browser_can_back, browser_can_forward) = browser_nav_exe
        .map(read_browser_nav_state)
        .unwrap_or((None, None));

    LiveSystemSnapshot {
        default_audio_output,
        media_playing,
        media_title,
        media_artist,
        display_mode,
        wifi_on,
        bluetooth_on,
        browser_can_back,
        browser_can_forward,
    }
}

#[cfg(windows)]
mod os {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Win32::Devices::Display::{
        GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_MODE_INFO,
        DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_TOPOLOGY_CLONE, DISPLAYCONFIG_TOPOLOGY_EXTEND,
        DISPLAYCONFIG_TOPOLOGY_EXTERNAL, DISPLAYCONFIG_TOPOLOGY_ID, DISPLAYCONFIG_TOPOLOGY_INTERNAL,
        QDC_DATABASE_CURRENT,
    };
    use windows::Win32::Foundation::{ERROR_SUCCESS, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    struct ComGuard {
        should_uninit: bool,
    }

    impl ComGuard {
        fn enter() -> Option<Self> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == S_OK || hr == S_FALSE {
                return Some(Self { should_uninit: true });
            }
            if hr == RPC_E_CHANGED_MODE {
                return Some(Self { should_uninit: false });
            }
            hr.ok().ok().map(|()| Self { should_uninit: false })
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    pub fn read_media_session() -> (Option<bool>, Option<String>, Option<String>) {
        let Some(_com) = ComGuard::enter() else {
            return (None, None, None);
        };
        let Ok(mgr_op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else {
            return (None, None, None);
        };
        let Ok(mgr) = mgr_op.get() else {
            return (None, None, None);
        };
        let Ok(session) = mgr.GetCurrentSession() else {
            return (None, None, None);
        };
        let playing = session
            .GetPlaybackInfo()
            .ok()
            .and_then(|info| info.PlaybackStatus().ok())
            .map(|status| status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);

        let (title, artist) = session
            .TryGetMediaPropertiesAsync()
            .ok()
            .and_then(|op| op.get().ok())
            .map(|props| {
                let raw_title = props.Title().ok().map(|s| s.to_string()).unwrap_or_default();
                let raw_artist = props.Artist().ok().map(|s| s.to_string()).unwrap_or_default();
                let t = raw_title.trim().to_string();
                let a = raw_artist.trim().to_string();
                (
                    if t.is_empty() { None } else { Some(t) },
                    if a.is_empty() { None } else { Some(a) },
                )
            })
            .unwrap_or((None, None));

        (playing, title, artist)
    }

    pub fn read_display_topology_key() -> Option<&'static str> {
        let mut path_count = 0u32;
        let mut mode_count = 0u32;
        if unsafe { GetDisplayConfigBufferSizes(QDC_DATABASE_CURRENT, &mut path_count, &mut mode_count) }
            != ERROR_SUCCESS
        {
            return None;
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
        let mut topology = DISPLAYCONFIG_TOPOLOGY_ID(0);
        if unsafe {
            QueryDisplayConfig(
                QDC_DATABASE_CURRENT,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                Some(&mut topology),
            )
        } != ERROR_SUCCESS
        {
            return None;
        }

        match topology {
            t if t == DISPLAYCONFIG_TOPOLOGY_INTERNAL => Some("internal"),
            t if t == DISPLAYCONFIG_TOPOLOGY_CLONE => Some("clone"),
            t if t == DISPLAYCONFIG_TOPOLOGY_EXTEND => Some("extend"),
            t if t == DISPLAYCONFIG_TOPOLOGY_EXTERNAL => Some("external"),
            _ => None,
        }
    }

    pub fn read_display_topology() -> Option<String> {
        read_display_topology_key().map(|key| match key {
            "internal" => "PC Only".to_string(),
            "clone" => "Duplicate".to_string(),
            "extend" => "Extend".to_string(),
            "external" => "Second Only".to_string(),
            _ => key.to_string(),
        })
    }
}

#[cfg(not(windows))]
mod os {
    pub fn read_media_session() -> (Option<bool>, Option<String>, Option<String>) {
        (None, None, None)
    }

    pub fn read_display_topology_key() -> Option<&'static str> {
        None
    }

    pub fn read_display_topology() -> Option<String> {
        None
    }
}

pub use os::read_display_topology_key;
