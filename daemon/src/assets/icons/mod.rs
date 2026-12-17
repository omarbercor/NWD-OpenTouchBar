#[cfg(windows)]
mod win32_extract;

use std::path::Path;

/// Generates a safe deterministic PNG asset filename for a Windows executable name.
pub fn app_icon_filename(exe_name: &str) -> String {
    let stem = Path::new(exe_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app");
    let sanitized: String = stem
        .bytes()
        .filter(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
        .map(|b| (b as char).to_ascii_lowercase())
        .take(48)
        .collect();
    if sanitized.is_empty() {
        "appicon_app.png".to_string()
    } else {
        format!("appicon_{sanitized}.png")
    }
}

/// Extracts the primary icon from a Windows executable as a 32-bit RGBA PNG.
pub fn extract_exe_icon_png(exe_path: &Path) -> Option<Vec<u8>> {
    extract_icon_at_index_png(exe_path, 0)
}

/// Extracts an icon at `icon_index` from a Windows `.exe` or `.dll` as a 32-bit RGBA PNG.
pub fn extract_icon_at_index_png(path: &Path, icon_index: i32) -> Option<Vec<u8>> {
    #[cfg(windows)]
    {
        win32_extract::extract_icon_at_index_png(path, icon_index)
    }
    #[cfg(not(windows))]
    {
        let _ = (path, icon_index);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_exe_names_into_valid_png_filenames() {
        assert_eq!(app_icon_filename("WindowsTerminal.exe"), "appicon_windowsterminal.png");
        assert_eq!(app_icon_filename("Code.exe"), "appicon_code.png");
        assert_eq!(app_icon_filename("..\\weird?.exe"), "appicon_weird.png");
    }

    #[cfg(windows)]
    #[test]
    fn extracts_valid_png_from_windows_native_apps() {
        let targets = [
            (r"C:\Windows\explorer.exe", 0),
            (r"C:\Windows\System32\Taskmgr.exe", 0),
            (r"C:\Windows\ImmersiveControlPanel\SystemSettings.exe", 0),
            (r"C:\Windows\System32\shell32.dll", 22),
        ];
        for (raw_path, idx) in targets {
            let p = Path::new(raw_path);
            if p.exists() {
                let png = extract_icon_at_index_png(p, idx)
                    .unwrap_or_else(|| panic!("extract icon {idx} from {raw_path}"));
                assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
            }
        }
    }
}
