use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::sync::Arc;

use anyhow::Result;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowTextW,
    GetWindowThreadProcessId, IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_TOOLWINDOW,
};

use super::{actions, WindowListProvider};
use crate::actions::audio::read_app_audio_states;
use crate::assets::AssetManager;
use crate::core::models::OpenWindow;
use crate::watcher::process_exe_path;

struct RawWindow {
    hwnd: u64,
    pid: u32,
    title: String,
    is_active: bool,
}

struct EnumState {
    foreground: HWND,
    raw_windows: Vec<RawWindow>,
}

/// Win32 enumerator and window focus/close controller for taskbar windows.
#[derive(Default)]
pub struct Win32WindowListProvider {
    assets: Option<Arc<AssetManager>>,
}

impl Win32WindowListProvider {
    pub fn new(assets: Arc<AssetManager>) -> Self {
        Self { assets: Some(assets) }
    }
}

impl WindowListProvider for Win32WindowListProvider {
    fn list_open_windows(&self) -> Vec<OpenWindow> {
        let foreground = unsafe { GetForegroundWindow() };
        let mut state = EnumState { foreground, raw_windows: Vec::new() };
        unsafe {
            let ptr = (&mut state as *mut EnumState) as isize;
            let _ = EnumWindows(Some(enum_window_proc), LPARAM(ptr));
        }

        let audio_states = read_app_audio_states();
        let mut windows: Vec<OpenWindow> = state
            .raw_windows
            .into_iter()
            .map(|raw| {
                let exe_path = process_exe_path(raw.pid);
                let exe_name = exe_path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "app.exe".to_string());
                let (icon_asset, icon_hash) = match (self.assets.as_deref(), exe_path.as_deref()) {
                    (Some(mgr), Some(path)) => match mgr.ensure_app_icon(&exe_name, path) {
                        Some((file, hash)) => (Some(file), Some(hash)),
                        None => (None, None),
                    },
                    _ => (None, None),
                };
                let (has_audio, audio_muted) = audio_states
                    .get(&exe_name.to_ascii_lowercase())
                    .copied()
                    .unwrap_or((false, false));

                OpenWindow {
                    hwnd: raw.hwnd,
                    exe_name,
                    title: raw.title,
                    is_active: raw.is_active,
                    icon_asset,
                    icon_hash,
                    has_audio,
                    audio_muted,
                }
            })
            .collect();

        windows.sort_by(|a, b| {
            a.exe_name
                .to_ascii_lowercase()
                .cmp(&b.exe_name.to_ascii_lowercase())
                .then(a.hwnd.cmp(&b.hwnd))
        });
        windows
    }

    fn focus_window(&self, hwnd_val: u64) -> Result<()> {
        actions::focus_window_hwnd(hwnd_val)
    }

    fn close_window(&self, hwnd_val: u64) -> Result<()> {
        actions::close_window_hwnd(hwnd_val)
    }
}

unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut EnumState);
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
        if !owner.0.is_null() {
            return BOOL(1);
        }
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
        return BOOL(1);
    }

    let mut cloaked: u32 = 0;
    let cloaked_res = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        (&mut cloaked as *mut u32).cast(),
        std::mem::size_of::<u32>() as u32,
    );
    if cloaked_res.is_ok() && cloaked != 0 {
        return BOOL(1);
    }

    let mut class_buf = [0u16; 128];
    let class_len = GetClassNameW(hwnd, &mut class_buf);
    if class_len > 0 {
        let class_name = OsString::from_wide(&class_buf[..class_len as usize])
            .to_string_lossy()
            .into_owned();
        if matches!(
            class_name.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Windows.UI.Core.CoreWindow"
        ) {
            return BOOL(1);
        }
    }

    let mut title_buf = [0u16; 256];
    let title_len = GetWindowTextW(hwnd, &mut title_buf);
    if title_len <= 0 {
        return BOOL(1);
    }
    let title = OsString::from_wide(&title_buf[..title_len as usize])
        .to_string_lossy()
        .into_owned();

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    state.raw_windows.push(RawWindow {
        hwnd: hwnd.0 as usize as u64,
        pid,
        title,
        is_active: hwnd == state.foreground,
    });
    BOOL(1)
}
