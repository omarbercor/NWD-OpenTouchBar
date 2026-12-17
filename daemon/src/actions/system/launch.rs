use std::path::{Path, PathBuf};

use anyhow::{bail, Result};

use super::platform;
use crate::watcher::windows::WindowListProvider;

/// Opens Windows File Explorer cleanly or jumps directly to a configured directory or alias.
pub fn execute_explorer_action(path: Option<&str>) -> Result<()> {
    let user_profile = std::env::var("USERPROFILE").ok();
    let target = resolve_explorer_target(path, user_profile.as_deref())?;
    match target {
        Some(dir) => {
            if !dir.is_dir() {
                bail!("explorer target '{}' is not an existing directory", dir.display());
            }
            let dir_str = dir.to_string_lossy().into_owned();
            platform::spawn_program("explorer.exe", &[dir_str.as_str()])
        }
        None => platform::spawn_program("explorer.exe", &[]),
    }
}

/// Opens an `http://` or `https://` URL using Win32 `ShellExecuteW`.
pub fn execute_open_url(url: &str) -> Result<()> {
    let validated = validate_http_url(url)?;
    platform::shell_open(validated)
}

/// Launches an application or focuses its existing open window if configured.
pub fn execute_launch_app(target: &str, args: &[String], focus_if_running: bool) -> Result<()> {
    let (program, exe_lower) = validate_launch_target(target)?;
    if focus_if_running {
        let provider = crate::watcher::windows::Win32WindowListProvider::default();
        if let Some(win) = provider.list_open_windows().into_iter().find(|w| {
            let win_exe = w.exe_name.to_ascii_lowercase();
            let win_stem = win_exe.strip_suffix(".exe").unwrap_or(&win_exe);
            let target_stem = exe_lower.strip_suffix(".exe").unwrap_or(&exe_lower);
            win_exe == exe_lower || win_stem == target_stem
        }) {
            return provider.focus_window(win.hwnd);
        }
    }

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    platform::spawn_program(program, &arg_refs)
}

/// Validates an HTTP/HTTPS URL before delegating to `ShellExecuteW`.
pub fn validate_http_url(url: &str) -> Result<&str> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .ok_or_else(|| anyhow::anyhow!("open_url requires an http:// or https:// URL"))?;
    if rest.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"') {
        bail!("invalid URL '{trimmed}'");
    }
    Ok(trimmed)
}

/// Resolves an Explorer folder target, expanding friendly aliases relative to `USERPROFILE`.
pub fn resolve_explorer_target(path: Option<&str>, user_profile: Option<&str>) -> Result<Option<PathBuf>> {
    let Some(raw) = path.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if raw.chars().any(|c| c.is_control()) {
        bail!("explorer path contains invalid control characters");
    }
    let known = match raw.to_ascii_lowercase().as_str() {
        "home" => Some(""),
        "downloads" => Some("Downloads"),
        "documents" => Some("Documents"),
        "desktop" => Some("Desktop"),
        "pictures" => Some("Pictures"),
        "music" => Some("Music"),
        "videos" => Some("Videos"),
        _ => None,
    };
    if let Some(sub) = known {
        let base = user_profile
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| anyhow::anyhow!("USERPROFILE not set for known folder '{raw}'"))?;
        return Ok(Some(if sub.is_empty() { PathBuf::from(base) } else { Path::new(base).join(sub) }));
    }
    Ok(Some(PathBuf::from(raw)))
}

/// Validates an application target string and extracts its lowercase filename for window matching.
pub fn validate_launch_target(target: &str) -> Result<(&str, String)> {
    let trimmed = target.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control()) {
        bail!("invalid launch_app target");
    }
    let basename = Path::new(trimmed)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    Ok((trimmed, basename))
}
