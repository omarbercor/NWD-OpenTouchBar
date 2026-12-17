#[cfg(windows)]
mod platform {
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::fs;
    use std::os::windows::ffi::OsStringExt;
    use std::path::{Path, PathBuf};

    use windows::core::{w, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER,
        HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, REG_VALUE_TYPE,
    };

    use super::super::{extract_exe_from_display_icon, is_helper_or_installer_exe, InstalledApp};

    struct RegKeyGuard(HKEY);
    impl Drop for RegKeyGuard {
        fn drop(&mut self) {
            unsafe { let _ = RegCloseKey(self.0); }
        }
    }

    pub fn list_installed_apps() -> Vec<InstalledApp> {
        let mut by_exe: BTreeMap<String, InstalledApp> = BTreeMap::new();
        let roots = [
            (HKEY_LOCAL_MACHINE, w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")),
            (HKEY_LOCAL_MACHINE, w!(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall")),
            (HKEY_CURRENT_USER, w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")),
        ];

        for (hive, subkey) in roots {
            let mut root_key = HKEY::default();
            if unsafe { RegOpenKeyExW(hive, subkey, 0, KEY_READ, &mut root_key) } != ERROR_SUCCESS {
                continue;
            }
            let _root_guard = RegKeyGuard(root_key);
            scan_uninstall_hive(root_key, &mut by_exe);
        }

        let mut list: Vec<InstalledApp> = by_exe.into_values().collect();
        list.sort_by_key(|a| a.name.to_ascii_lowercase());
        list
    }

    fn scan_uninstall_hive(root_key: HKEY, by_exe: &mut BTreeMap<String, InstalledApp>) {
        let mut index = 0u32;
        loop {
            let mut name_buf = [0u16; 257];
            let mut name_len = 256u32;
            let status = unsafe {
                RegEnumKeyExW(
                    root_key,
                    index,
                    PWSTR(name_buf.as_mut_ptr()),
                    &mut name_len,
                    None,
                    PWSTR::null(),
                    None,
                    None,
                )
            };
            index += 1;
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            if status != ERROR_SUCCESS {
                continue;
            }

            name_buf[(name_len as usize).min(256)] = 0;
            let mut app_key = HKEY::default();
            if unsafe { RegOpenKeyExW(root_key, PCWSTR(name_buf.as_ptr()), 0, KEY_READ, &mut app_key) }
                != ERROR_SUCCESS
            {
                continue;
            }
            let _app_guard = RegKeyGuard(app_key);

            let Some(display_name) = read_reg_sz(app_key, w!("DisplayName")) else { continue };
            let display_name = display_name.trim().to_string();
            if display_name.is_empty() {
                continue;
            }

            let resolved = resolve_app_exe(app_key);
            let Some(exe_path) = resolved else { continue };
            let Some(exe_name) = exe_path.file_name().and_then(|n| n.to_str()) else { continue };
            if is_helper_or_installer_exe(exe_name) {
                continue;
            }

            let entry = InstalledApp {
                name: display_name,
                exe_name: exe_name.to_string(),
                exe_path: exe_path.to_string_lossy().into_owned(),
            };
            by_exe
                .entry(exe_name.to_ascii_lowercase())
                .and_modify(|existing| {
                    if entry.name.len() < existing.name.len() {
                        *existing = entry.clone();
                    }
                })
                .or_insert(entry);
        }
    }

    fn resolve_app_exe(app_key: HKEY) -> Option<PathBuf> {
        read_reg_sz(app_key, w!("DisplayIcon"))
            .and_then(|raw| extract_exe_from_display_icon(&raw))
            .map(PathBuf::from)
            .filter(|p| {
                p.is_file()
                    && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| !is_helper_or_installer_exe(n))
            })
            .or_else(|| {
                read_reg_sz(app_key, w!("InstallLocation"))
                    .map(|loc| PathBuf::from(loc.trim().trim_matches('"')))
                    .filter(|dir| dir.is_dir())
                    .and_then(|dir| find_main_exe_in_dir(&dir))
            })
    }

    fn read_reg_sz(key: HKEY, value_name: PCWSTR) -> Option<String> {
        let mut val_type = REG_VALUE_TYPE(0);
        let mut size_bytes = 0u32;
        if unsafe { RegQueryValueExW(key, value_name, None, Some(&mut val_type), None, Some(&mut size_bytes)) }
            != ERROR_SUCCESS
            || val_type != REG_SZ
            || size_bytes < 2
        {
            return None;
        }
        let mut buf = vec![0u16; (size_bytes as usize / 2) + 1];
        let mut actual = (buf.len() * 2) as u32;
        if unsafe {
            RegQueryValueExW(
                key,
                value_name,
                None,
                Some(&mut val_type),
                Some(buf.as_mut_ptr().cast()),
                Some(&mut actual),
            )
        } != ERROR_SUCCESS
        {
            return None;
        }
        let words = (actual as usize / 2).min(buf.len());
        let len = buf[..words].iter().position(|&c| c == 0).unwrap_or(words);
        Some(OsString::from_wide(&buf[..len]).to_string_lossy().into_owned())
    }

    fn find_main_exe_in_dir(dir: &Path) -> Option<PathBuf> {
        let mut best: Option<(u64, PathBuf)> = None;
        collect_exes_shallow(dir, 0, &mut best);
        best.map(|(_, p)| p)
    }

    fn collect_exes_shallow(dir: &Path, depth: u8, best: &mut Option<(u64, PathBuf)>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth == 0 {
                    collect_exes_shallow(&path, 1, best);
                }
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
            if !name.to_ascii_lowercase().ends_with(".exe") || is_helper_or_installer_exe(name) {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if best.as_ref().is_none_or(|(best_size, _)| size > *best_size) {
                *best = Some((size, path));
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::super::InstalledApp;

    pub fn list_installed_apps() -> Vec<InstalledApp> {
        Vec::new()
    }
}

pub use platform::list_installed_apps;
