mod launch;

#[cfg(test)]
mod tests;

use anyhow::{bail, Result};

use crate::actions::keys;
use crate::actions::state::{is_firefox_family, read_display_topology_key};
use crate::watcher::{ForegroundProvider, Win32ForegroundProvider};

pub use launch::{
    execute_explorer_action, execute_launch_app, execute_open_url, resolve_explorer_target,
    validate_http_url, validate_launch_target,
};

/// Executes a built-in Windows system or desktop navigation operation.
pub fn execute_system_action(operation: &str, page: Option<&str>) -> Result<()> {
    match operation.trim().to_ascii_lowercase().as_str() {
        "lock_workstation" => platform::lock_workstation(),
        "open_settings" => {
            let uri = build_settings_uri(page)?;
            platform::shell_open(&uri)
        }
        "task_manager" => keys::send_shortcut(&["Ctrl".into(), "Shift".into(), "Esc".into()]),
        "start_menu" => keys::send_shortcut(&["Win".into()]),
        "search" | "windows_search" => keys::send_shortcut(&["Win".into(), "S".into()]),
        "task_view" => keys::send_shortcut(&["Win".into(), "Tab".into()]),
        "snip" | "screenshot" => keys::send_shortcut(&["Win".into(), "Shift".into(), "S".into()]),
        "clipboard_history" => keys::send_shortcut(&["Win".into(), "V".into()]),
        "emoji_picker" => keys::send_shortcut(&["Win".into(), ".".into()]),
        "voice_typing" => keys::send_shortcut(&["Win".into(), "H".into()]),
        "show_desktop" => keys::send_shortcut(&["Win".into(), "D".into()]),
        "desktop_prev" => keys::send_shortcut(&["Win".into(), "Ctrl".into(), "Left".into()]),
        "desktop_next" => keys::send_shortcut(&["Win".into(), "Ctrl".into(), "Right".into()]),
        "desktop_new" => keys::send_shortcut(&["Win".into(), "Ctrl".into(), "D".into()]),
        "snap_left" => keys::send_shortcut(&["Win".into(), "Left".into()]),
        "snap_right" => keys::send_shortcut(&["Win".into(), "Right".into()]),
        "snap_maximize" => keys::send_shortcut(&["Win".into(), "Up".into()]),
        "browser_back" => keys::send_shortcut(&["Alt".into(), "Left".into()]),
        "browser_forward" => keys::send_shortcut(&["Alt".into(), "Right".into()]),
        "browser_incognito" => open_browser_incognito(),
        other => bail!("unsupported system operation '{other}'"),
    }
}

fn open_browser_incognito() -> Result<()> {
    let exe = Win32ForegroundProvider
        .current_foreground()
        .map(|app| app.exe_name)
        .unwrap_or_default();
    if is_firefox_family(&exe) {
        keys::send_shortcut(&["Ctrl".into(), "Shift".into(), "P".into()])
    } else {
        keys::send_shortcut(&["Ctrl".into(), "Shift".into(), "N".into()])
    }
}

const DEFAULT_DISPLAY_CYCLE: [&str; 4] = ["extend", "internal", "external", "clone"];

/// Picks the next valid Windows display topology for direct `cycle` switching.
pub fn resolve_next_display_mode(current: Option<&str>, configured: &[String]) -> String {
    let mut order: Vec<String> = configured
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "extend" | "internal" | "external" | "clone"))
        .collect();
    if order.is_empty() {
        order = DEFAULT_DISPLAY_CYCLE.iter().map(|s| (*s).to_string()).collect();
    }
    let cur = current.unwrap_or("").trim().to_ascii_lowercase();
    match order.iter().position(|m| m == &cur) {
        Some(idx) => order[(idx + 1) % order.len()].clone(),
        None => order[0].clone(),
    }
}

/// Executes a Windows multi-monitor projection action via `DisplaySwitch.exe` or `Win+P`.
pub fn execute_display_action(mode: &str, modes: &[String]) -> Result<()> {
    let norm = mode.trim().to_ascii_lowercase();
    let target = if norm == "cycle" {
        resolve_next_display_mode(read_display_topology_key(), modes)
    } else {
        norm
    };
    match target.as_str() {
        "panel" => keys::send_shortcut(&["Win".into(), "P".into()]),
        "internal" => platform::spawn_program("DisplaySwitch.exe", &["/internal"]),
        "clone" => platform::spawn_program("DisplaySwitch.exe", &["/clone"]),
        "extend" => platform::spawn_program("DisplaySwitch.exe", &["/extend"]),
        "external" => platform::spawn_program("DisplaySwitch.exe", &["/external"]),
        other => bail!("unsupported display mode '{other}'"),
    }
}

/// Executes a native Windows power action (`lock`, `sleep`, `hibernate`, `restart`, `shutdown`).
pub fn execute_power_action(operation: &str) -> Result<()> {
    match operation.trim().to_ascii_lowercase().as_str() {
        "lock" => platform::lock_workstation(),
        "sleep" => platform::suspend(false),
        "hibernate" => platform::suspend(true),
        "restart" => platform::spawn_program("shutdown.exe", &["/r", "/t", "0"]),
        "shutdown" => platform::spawn_program("shutdown.exe", &["/s", "/t", "0"]),
        other => bail!("unsupported power operation '{other}'"),
    }
}

/// Validates optional `ms-settings:` subpage and constructs its URI.
pub fn build_settings_uri(page: Option<&str>) -> Result<String> {
    let Some(raw) = page.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok("ms-settings:".to_string());
    };
    if !raw.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        bail!("invalid settings page identifier '{raw}'");
    }
    Ok(format!("ms-settings:{raw}"))
}

#[cfg(windows)]
pub(super) mod platform {
    use anyhow::{bail, Context, Result};
    use windows::Win32::Foundation::{BOOLEAN, HWND};
    use windows::Win32::System::Power::SetSuspendState;
    use windows::Win32::System::Shutdown::LockWorkStation;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_core::{w, PCWSTR};

    pub fn lock_workstation() -> Result<()> {
        unsafe { LockWorkStation() }.context("LockWorkStation failed")
    }

    pub fn suspend(hibernate: bool) -> Result<()> {
        let ok = unsafe {
            SetSuspendState(BOOLEAN::from(hibernate), BOOLEAN::from(false), BOOLEAN::from(false))
        };
        if !ok.as_bool() {
            bail!("SetSuspendState failed");
        }
        Ok(())
    }

    pub fn shell_open(target: &str) -> Result<()> {
        let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        let res = unsafe {
            ShellExecuteW(
                HWND::default(),
                w!("open"),
                PCWSTR(wide.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res.0 as isize) <= 32 {
            bail!("ShellExecuteW failed with code {}", res.0 as isize);
        }
        Ok(())
    }

    pub fn spawn_program(program: &str, args: &[&str]) -> Result<()> {
        std::process::Command::new(program)
            .args(args)
            .spawn()
            .with_context(|| format!("launching '{program}'"))?;
        Ok(())
    }
}

#[cfg(not(windows))]
pub(super) mod platform {
    use anyhow::Result;

    pub fn lock_workstation() -> Result<()> { Ok(()) }
    pub fn suspend(_hibernate: bool) -> Result<()> { Ok(()) }
    pub fn shell_open(_target: &str) -> Result<()> { Ok(()) }
    pub fn spawn_program(_program: &str, _args: &[&str]) -> Result<()> { Ok(()) }
}
