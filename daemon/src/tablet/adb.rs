use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdbDeviceState {
    Ready,
    Unauthorized,
    OfflineOrNone,
}

/// Parses `adb devices` stdout to detect ready or unauthorized Android devices.
pub fn parse_adb_devices_state(stdout: &str) -> AdbDeviceState {
    let mut saw_unauth = false;
    for line in stdout.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let _serial = parts.next();
        match parts.next() {
            Some("device") => return AdbDeviceState::Ready,
            Some("unauthorized") => saw_unauth = true,
            _ => {}
        }
    }
    if saw_unauth { AdbDeviceState::Unauthorized } else { AdbDeviceState::OfflineOrNone }
}

pub fn find_adb_exe() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("tools").join("adb.exe");
            if bundled.is_file() {
                return Some(bundled);
            }
        }
    }
    let cwd_bundled = PathBuf::from("tools").join("adb.exe");
    if cwd_bundled.is_file() {
        return Some(cwd_bundled);
    }
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let sdk = PathBuf::from(local_app).join("Android").join("Sdk").join("platform-tools").join("adb.exe");
        if sdk.is_file() {
            return Some(sdk);
        }
    }
    which_on_path("adb.exe")
}

pub fn find_apk_path() -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("android"));
        }
    }
    dirs.push(PathBuf::from("android"));
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut apks: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("apk")))
                .collect();
            apks.sort();
            if let Some(first) = apks.into_iter().next() {
                return Some(first);
            }
        }
    }
    let dev_apk = PathBuf::from("android-client").join("app").join("build").join("outputs").join("apk").join("debug").join("app-debug.apk");
    dev_apk.is_file().then_some(dev_apk)
}

fn which_on_path(binary: &str) -> Option<PathBuf> {
    let path_env = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_env) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn run_adb(adb: &Path, args: &[&str]) -> std::io::Result<Output> {
    let mut cmd = Command::new(adb);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output()
}
