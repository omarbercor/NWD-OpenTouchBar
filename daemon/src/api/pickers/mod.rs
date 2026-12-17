mod installed_apps;
mod native_dialogs;

#[cfg(test)]
mod tests;

use serde::Serialize;

/// Installed desktop application or executable entry returned to Web Studio.
#[derive(Debug, Clone, Serialize)]
pub struct InstalledApp {
    pub name: String,
    pub exe_name: String,
    pub exe_path: String,
}

/// Cleans a Win32 `DisplayIcon` registry value into a usable `.exe` path if it points to one.
pub fn extract_exe_from_display_icon(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        trimmed.split(',').next().unwrap_or("")
    }
    .trim();

    if candidate.to_ascii_lowercase().ends_with(".exe") {
        Some(candidate.to_string())
    } else {
        None
    }
}

pub fn is_helper_or_installer_exe(exe_name: &str) -> bool {
    let lower = exe_name.to_ascii_lowercase();
    const SKIP: &[&str] = &[
        "unins",
        "uninstall",
        "msiexec",
        "setup",
        "vc_redist",
        "dxsetup",
        "redist",
        "crash",
        "unitycrashhandler",
        "updater",
        "update.exe",
        "helper",
        "reporter",
    ];
    SKIP.iter().any(|pat| lower.contains(pat))
}

/// Lists installed Windows desktop programs by scanning Uninstall registry entries.
pub fn list_installed_apps() -> Vec<InstalledApp> {
    installed_apps::list_installed_apps()
}

/// Opens a native Windows file-open dialog filtered to `*.exe`.
pub fn pick_executable_dialog() -> anyhow::Result<Option<InstalledApp>> {
    native_dialogs::pick_executable_dialog()
}

/// Opens a native Windows folder-picker dialog.
pub fn pick_folder_dialog() -> anyhow::Result<Option<String>> {
    native_dialogs::pick_folder_dialog()
}
