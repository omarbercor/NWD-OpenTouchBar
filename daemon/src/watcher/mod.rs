pub mod windows;

#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{watch, RwLock};
use tracing::{debug, info};

use crate::config::ProfileStore;
use crate::core::models::ActiveContext;

/// Snapshot of the currently focused desktop window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundApp {
    pub exe_name: String,
    pub window_title: String,
}

/// Abstraction over OS-specific foreground window inspection.
pub trait ForegroundProvider: Send + Sync {
    fn current_foreground(&self) -> Option<ForegroundApp>;
}

/// Polls the active window and updates `context_tx` whenever the active app or profile changes.
pub async fn run_watcher_loop(
    provider: Arc<dyn ForegroundProvider>,
    profiles: Arc<RwLock<ProfileStore>>,
    poll_interval: Duration,
    context_tx: watch::Sender<ActiveContext>,
    mut profiles_rev_rx: watch::Receiver<u64>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(poll_interval);
    let mut last_key: Option<(String, String)> = None;

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    debug!("Foreground watcher shutting down");
                    break;
                }
            }
            changed = profiles_rev_rx.changed() => {
                if changed.is_ok() {
                    // Force immediate re-evaluation of the foreground app against updated profiles.
                    last_key = None;
                }
            }
            _ = ticker.tick() => {
                if let Some(app) = provider.current_foreground() {
                    let profile = {
                        let guard = profiles.read().await;
                        guard.resolve_for_exe(&app.exe_name).clone()
                    };
                    let next_key = (app.exe_name.clone(), profile.id.clone());
                    if last_key.as_ref() != Some(&next_key) {
                        info!(
                            active_exe = %app.exe_name,
                            profile_id = %profile.id,
                            window_title = %app.window_title,
                            "Active context changed"
                        );
                        let _ = context_tx.send(ActiveContext {
                            exe_name: app.exe_name,
                            window_title: app.window_title,
                            profile_id: profile.id,
                            profile_name: profile.name,
                        });
                        last_key = Some(next_key);
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    use super::{ForegroundApp, ForegroundProvider};

    /// RAII wrapper ensuring Win32 process handles are always closed.
    struct OwnedHandle(HANDLE);
    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                unsafe { let _ = CloseHandle(self.0); }
            }
        }
    }

    /// Windows foreground application detector using Win32 APIs.
    #[derive(Debug, Default)]
    pub struct Win32ForegroundProvider;

    impl ForegroundProvider for Win32ForegroundProvider {
        fn current_foreground(&self) -> Option<ForegroundApp> {
            unsafe {
                let hwnd: HWND = GetForegroundWindow();
                if hwnd.0.is_null() {
                    return None;
                }
                let mut pid: u32 = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid == 0 {
                    return None;
                }
                let exe_name = process_exe_name(pid)?;
                let window_title = read_window_title(hwnd);
                Some(ForegroundApp { exe_name, window_title })
            }
        }
    }

    /// Reads the executable full path for a running process ID.
    pub fn process_exe_path(pid: u32) -> Option<std::path::PathBuf> {
        if pid == 0 {
            return None;
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let owned = OwnedHandle(handle);
            read_process_exe_path(owned.0)
        }
    }

    /// Reads the executable basename for a running process ID.
    pub fn process_exe_name(pid: u32) -> Option<String> {
        let full = process_exe_path(pid)?;
        Some(full.file_name()?.to_string_lossy().into_owned())
    }

    unsafe fn read_process_exe_path(handle: HANDLE) -> Option<std::path::PathBuf> {
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        QueryFullProcessImageNameW(handle, PROCESS_NAME_FORMAT(0), PWSTR(buf.as_mut_ptr()), &mut len)
            .ok()?;
        Some(std::path::PathBuf::from(OsString::from_wide(&buf[..len as usize])))
    }

    unsafe fn read_window_title(hwnd: HWND) -> String {
        let mut buf = vec![0u16; 512];
        let copied = GetWindowTextW(hwnd, &mut buf);
        if copied <= 0 {
            return String::new();
        }
        OsString::from_wide(&buf[..copied as usize]).to_string_lossy().into_owned()
    }
}

#[cfg(not(windows))]
mod platform {
    use std::path::PathBuf;
    use super::{ForegroundApp, ForegroundProvider};

    /// No-op provider on non-Windows targets so unit tests remain portable.
    #[derive(Debug, Default)]
    pub struct Win32ForegroundProvider;

    impl ForegroundProvider for Win32ForegroundProvider {
        fn current_foreground(&self) -> Option<ForegroundApp> { None }
    }

    pub fn process_exe_path(_pid: u32) -> Option<PathBuf> { None }
    pub fn process_exe_name(_pid: u32) -> Option<String> { None }
}

pub use platform::{process_exe_name, process_exe_path, Win32ForegroundProvider};
