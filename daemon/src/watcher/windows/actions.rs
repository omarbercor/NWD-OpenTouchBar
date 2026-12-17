use std::ffi::c_void;

use anyhow::{bail, Context, Result};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindow,
    PostMessageW, SetForegroundWindow, ShowWindow, SW_RESTORE, WM_CLOSE,
};

pub(super) fn focus_window_hwnd(hwnd_val: u64) -> Result<()> {
    let hwnd = HWND(hwnd_val as usize as *mut c_void);
    if !unsafe { IsWindow(hwnd) }.as_bool() {
        bail!("window handle {hwnd_val} is no longer valid");
    }
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        if SetForegroundWindow(hwnd).as_bool() {
            return Ok(());
        }

        let fg = GetForegroundWindow();
        let fg_tid = if !fg.0.is_null() { GetWindowThreadProcessId(fg, None) } else { 0 };
        let cur_tid = GetCurrentThreadId();
        if fg_tid != 0 && fg_tid != cur_tid {
            let _ = AttachThreadInput(cur_tid, fg_tid, true);
            let _ = BringWindowToTop(hwnd);
            let ok = SetForegroundWindow(hwnd).as_bool();
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
            if ok {
                return Ok(());
            }
        }
    }
    bail!("Windows refused foreground switch for hwnd {hwnd_val}")
}

pub(super) fn close_window_hwnd(hwnd_val: u64) -> Result<()> {
    let hwnd = HWND(hwnd_val as usize as *mut c_void);
    if !unsafe { IsWindow(hwnd) }.as_bool() {
        bail!("window handle {hwnd_val} is no longer valid");
    }
    unsafe {
        PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0))
            .with_context(|| format!("PostMessageW(WM_CLOSE) failed for hwnd {hwnd_val}"))?;
    }
    Ok(())
}
