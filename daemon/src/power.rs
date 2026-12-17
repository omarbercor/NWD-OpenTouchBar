use tokio::sync::watch;

use crate::core::models::HostPowerState;

/// Tracks combined Windows session lock, display power, sleep, and shutdown transitions cleanly.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PowerStateTracker {
    locked: bool,
    display_off: bool,
    suspended: bool,
    shutting_down: bool,
}

impl PowerStateTracker {
    pub fn on_session_lock(&mut self) -> HostPowerState {
        self.locked = true;
        self.current()
    }

    pub fn on_session_unlock(&mut self) -> HostPowerState {
        self.locked = false;
        self.suspended = false;
        self.display_off = false;
        self.current()
    }

    pub fn on_display_state(&mut self, display_on: bool) -> HostPowerState {
        self.display_off = !display_on;
        self.current()
    }

    pub fn on_suspend(&mut self) -> HostPowerState {
        self.suspended = true;
        self.current()
    }

    pub fn on_resume(&mut self) -> HostPowerState {
        self.suspended = false;
        self.display_off = false;
        self.current()
    }

    pub fn on_shutdown(&mut self) -> HostPowerState {
        self.shutting_down = true;
        self.current()
    }

    pub fn current(&self) -> HostPowerState {
        if self.shutting_down {
            HostPowerState::shutdown()
        } else if self.suspended {
            HostPowerState::suspended()
        } else if self.display_off {
            HostPowerState::display_off()
        } else if self.locked {
            HostPowerState::locked()
        } else {
            HostPowerState::active()
        }
    }
}

/// Spawns a background Win32 window listening for lock, display, sleep/resume, and shutdown events.
pub fn spawn_power_watcher(
    power_tx: watch::Sender<HostPowerState>,
    shutdown_rx: watch::Receiver<bool>,
) -> Option<std::thread::JoinHandle<()>> {
    #[cfg(windows)]
    {
        Some(std::thread::spawn(move || {
            win_power::run_power_loop(power_tx, shutdown_rx);
        }))
    }
    #[cfg(not(windows))]
    {
        let _ = (power_tx, shutdown_rx);
        None
    }
}

#[cfg(windows)]
mod win_power {
    use tokio::sync::watch;
    use tracing::{info, warn};
    use windows::core::{w, GUID};
    use windows::Win32::Foundation::{HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Power::{
        RegisterPowerSettingNotification, UnregisterPowerSettingNotification, HPOWERNOTIFY,
        POWERBROADCAST_SETTING,
    };
    use windows::Win32::System::RemoteDesktop::{
        NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetWindowLongPtrW, PostMessageW, PostQuitMessage, RegisterClassW, SetWindowLongPtrW,
        TranslateMessage, DEVICE_NOTIFY_WINDOW_HANDLE, GWLP_USERDATA, MSG, PBT_APMRESUMEAUTOMATIC,
        PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE, WINDOW_EX_STYLE, WM_CLOSE,
        WM_DESTROY, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE,
        WNDCLASSW, WS_OVERLAPPED,
    };

    use super::PowerStateTracker;
    use crate::core::models::HostPowerState;

    const WTS_SESSION_LOGOFF: u32 = 0x6;
    const WTS_SESSION_LOCK: u32 = 0x7;
    const WTS_SESSION_UNLOCK: u32 = 0x8;
    // GUID_CONSOLE_DISPLAY_STATE: {6FE69556-704A-47A0-8F24-C28D936FDA47}
    const CONSOLE_DISPLAY_STATE_GUID: GUID = GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);

    struct PowerContext {
        tracker: PowerStateTracker,
        power_tx: watch::Sender<HostPowerState>,
        display_notify: Option<HPOWERNOTIFY>,
    }

    pub fn run_power_loop(
        power_tx: watch::Sender<HostPowerState>,
        mut shutdown_rx: watch::Receiver<bool>,
    ) {
        unsafe {
            let hmod = GetModuleHandleW(None).unwrap_or_default();
            let hinst = HINSTANCE::from(hmod);
            let class_name = w!("NWDOpenTouchBarPowerWnd");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(power_wnd_proc),
                hInstance: hinst,
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wc);

            // Hidden top-level WS_OVERLAPPED window (not HWND_MESSAGE) so broadcasts arrive.
            let hwnd = match CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class_name,
                w!("NWD OpenTouchBar Power"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                hinst,
                None,
            ) {
                Ok(hwnd) => hwnd,
                Err(err) => {
                    warn!(error = %err, "Failed creating Windows power/session watcher window");
                    return;
                }
            };

            if let Err(err) = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) {
                warn!(error = %err, "Failed registering WTS session notifications");
            }
            let display_notify = RegisterPowerSettingNotification(
                HANDLE(hwnd.0),
                &CONSOLE_DISPLAY_STATE_GUID,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            )
            .ok();
            info!(
                display_listener = display_notify.is_some(),
                "Windows power/session watcher active"
            );

            let ctx = Box::new(PowerContext {
                tracker: PowerStateTracker::default(),
                power_tx,
                display_notify,
            });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);

            let hwnd_val = hwnd.0 as usize;
            std::thread::spawn(move || {
                if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_time().build() {
                    rt.block_on(async {
                        while !*shutdown_rx.borrow() {
                            if shutdown_rx.changed().await.is_err() {
                                break;
                            }
                        }
                    });
                }
                let _ = PostMessageW(HWND(hwnd_val as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
            });

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PowerContext;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
            }
        }
    }

    fn publish_if_changed(ctx: &PowerContext, next: HostPowerState) {
        let mut changed = false;
        ctx.power_tx.send_if_modified(|cur| {
            let keep_specific_shutdown = next.state == "shutdown"
                && matches!(cur.state.as_str(), "restarting" | "shutting_down");
            let keep_specific_suspend = next.state == "suspended"
                && matches!(cur.state.as_str(), "hibernating" | "suspending");
            if keep_specific_shutdown || keep_specific_suspend || *cur == next {
                false
            } else {
                *cur = next.clone();
                changed = true;
                true
            }
        });
        if changed {
            info!(state = %next.state, idle_mode = ?next.idle_mode, "Host power state changed");
        }
    }

    unsafe extern "system" fn power_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PowerContext;
        match msg {
            WM_WTSSESSION_CHANGE if !ptr.is_null() => {
                let ctx = &mut *ptr;
                let next = match wparam.0 as u32 {
                    WTS_SESSION_LOCK => Some(ctx.tracker.on_session_lock()),
                    WTS_SESSION_UNLOCK => Some(ctx.tracker.on_session_unlock()),
                    WTS_SESSION_LOGOFF => Some(ctx.tracker.on_shutdown()),
                    _ => None,
                };
                if let Some(state) = next {
                    publish_if_changed(ctx, state);
                }
                LRESULT(0)
            }
            WM_POWERBROADCAST if !ptr.is_null() => {
                let ctx = &mut *ptr;
                let event = wparam.0 as u32;
                if event == PBT_APMSUSPEND {
                    let state = ctx.tracker.on_suspend();
                    publish_if_changed(ctx, state);
                } else if event == PBT_APMRESUMEAUTOMATIC || event == PBT_APMRESUMESUSPEND {
                    let state = ctx.tracker.on_resume();
                    publish_if_changed(ctx, state);
                } else if event == PBT_POWERSETTINGCHANGE && lparam.0 != 0 {
                    let setting = &*(lparam.0 as *const POWERBROADCAST_SETTING);
                    if setting.PowerSetting == CONSOLE_DISPLAY_STATE_GUID && setting.DataLength >= 1 {
                        let display_on = setting.Data[0] != 0;
                        let state = ctx.tracker.on_display_state(display_on);
                        publish_if_changed(ctx, state);
                    }
                }
                LRESULT(1)
            }
            WM_QUERYENDSESSION => LRESULT(1),
            WM_ENDSESSION => {
                if wparam.0 != 0 && !ptr.is_null() {
                    let ctx = &mut *ptr;
                    let state = ctx.tracker.on_shutdown();
                    publish_if_changed(ctx, state);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                if !ptr.is_null() {
                    if let Some(handle) = (*ptr).display_notify.take() {
                        let _ = UnregisterPowerSettingNotification(handle);
                    }
                }
                let _ = WTSUnRegisterSessionNotification(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_handles_lock_unlock() {
        let mut tracker = PowerStateTracker::default();
        assert_eq!(tracker.current(), HostPowerState::active());
        assert_eq!(tracker.on_session_lock(), HostPowerState::locked());
        assert_eq!(tracker.on_session_unlock(), HostPowerState::active());
    }

    #[test]
    fn tracker_handles_display_off_and_lock_priority() {
        let mut tracker = PowerStateTracker::default();
        assert_eq!(tracker.on_session_lock(), HostPowerState::locked());
        assert_eq!(tracker.on_display_state(false), HostPowerState::display_off());
        assert_eq!(tracker.on_display_state(true), HostPowerState::locked());
        assert_eq!(tracker.on_session_unlock(), HostPowerState::active());
    }

    #[test]
    fn tracker_preserves_lock_across_suspend_resume() {
        let mut tracker = PowerStateTracker::default();
        assert_eq!(tracker.on_session_lock(), HostPowerState::locked());
        assert_eq!(tracker.on_suspend(), HostPowerState::suspended());
        assert_eq!(tracker.on_resume(), HostPowerState::locked());
        assert_eq!(tracker.on_session_unlock(), HostPowerState::active());
    }

    #[test]
    fn tracker_handles_active_suspend_resume_and_shutdown() {
        let mut tracker = PowerStateTracker::default();
        assert_eq!(tracker.on_display_state(false), HostPowerState::display_off());
        assert_eq!(tracker.on_display_state(true), HostPowerState::active());
        assert_eq!(tracker.on_suspend(), HostPowerState::suspended());
        assert_eq!(tracker.on_resume(), HostPowerState::active());
        assert_eq!(tracker.on_shutdown(), HostPowerState::shutdown());
        assert_eq!(tracker.on_resume(), HostPowerState::shutdown());
    }
}
