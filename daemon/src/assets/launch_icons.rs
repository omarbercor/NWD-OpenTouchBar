use std::collections::HashSet;
use std::env;
use std::path::{Path, PathBuf};

use crate::config::ProfileStore;
use crate::core::models::{
    resolve_effective_profile, ActionConfig, DeckItem, GlobalDefaults, IconSpec, Profile,
};
use crate::core::protocol::AssetManifestEntry;

use super::AssetManager;

/// Resolves an explicit file path or executable name on `PATH` / `System32`.
pub fn resolve_launch_target_path(target: &str) -> Option<PathBuf> {
    let clean = target.trim().trim_matches('"');
    if clean.is_empty() {
        return None;
    }
    let direct = Path::new(clean);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }
    let has_sep = clean.contains('\\') || clean.contains('/');
    if has_sep {
        return None;
    }
    let with_exe = if clean.to_ascii_lowercase().ends_with(".exe") {
        clean.to_string()
    } else {
        format!("{clean}.exe")
    };
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let candidate = dir.join(&with_exe);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(win_dir) = env::var_os("WINDIR") {
        let sys32 = PathBuf::from(win_dir).join("System32").join(&with_exe);
        if sys32.is_file() {
            return Some(sys32);
        }
    }
    None
}

/// Extracts real `.exe` icons for `launch_app` buttons lacking a custom asset.
pub fn enrich_profile_launch_icons(profile: &mut Profile, assets: &AssetManager) -> Vec<AssetManifestEntry> {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    let items_iter = profile
        .items
        .iter_mut()
        .chain(profile.sidebar.iter_mut().flat_map(|s| s.items.iter_mut()));
    for item in items_iter {
        if let Some(entry) = enrich_single_item(item, assets) {
            if seen.insert(entry.filename.clone()) {
                entries.push(entry);
            }
        }
    }
    entries
}

/// Collects manifest entries for desktop wallpaper, custom assets, and auto-extracted `launch_app` icons.
pub fn collect_all_manifest_assets(
    store: &ProfileStore,
    globals: &GlobalDefaults,
    assets: &AssetManager,
    screen_w: u32,
    screen_h: u32,
) -> Vec<AssetManifestEntry> {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    if let Some(wall) = assets.desktop_wallpaper_manifest_entry(screen_w, screen_h) {
        if seen.insert(wall.filename.clone()) {
            entries.push(wall);
        }
    }
    for filename in store.custom_asset_filenames_with_globals(globals) {
        if let Some(entry) = assets.asset_manifest_entry(&filename, screen_w, screen_h) {
            if seen.insert(entry.filename.clone()) {
                entries.push(entry);
            }
        }
    }
    let all_items = store
        .list()
        .into_iter()
        .flat_map(|p| {
            let eff = resolve_effective_profile(&p, globals);
            let side = eff.sidebar.map(|s| s.items).unwrap_or_default();
            eff.items.into_iter().chain(side)
        });

    for mut item in all_items {
        if let Some(entry) = enrich_single_item(&mut item, assets) {
            if seen.insert(entry.filename.clone()) {
                entries.push(entry);
            }
        }
    }
    entries
}

fn enrich_single_item(item: &mut DeckItem, assets: &AssetManager) -> Option<AssetManifestEntry> {
    if matches!(&item.icon, Some(IconSpec::Detailed { use_app_icon: Some(false), .. })) {
        return None;
    }
    let action = item.action.as_ref()?;
    let already_has_asset = matches!(
        &item.icon,
        Some(IconSpec::Simple(a)) | Some(IconSpec::Detailed { asset: Some(a), .. })
            if !a.trim().is_empty()
    );
    if already_has_asset {
        return None;
    }

    let (filename, hash) = match action {
        ActionConfig::OpenUrl { url } => {
            let (_, fname) = super::favicons::favicon_asset_for_url(url)?;
            assets.get_cached_icon_entry(&fname)?
        }
        _ => {
            let (icon_path, icon_index, key_name) = resolve_action_native_icon(action)?;
            assets.ensure_indexed_icon(&key_name, &icon_path, icon_index)?
        }
    };
    item.icon = Some(match item.icon.take() {
        Some(IconSpec::Detailed { name, active_name, show_label, use_app_icon, .. }) => IconSpec::Detailed {
            name, active_name, asset: Some(filename.clone()), show_label, use_app_icon,
        },
        _ => IconSpec::Detailed {
            name: None, active_name: None, asset: Some(filename.clone()), show_label: true, use_app_icon: None,
        },
    });
    item.icon_hash = Some(hash.clone());
    Some(AssetManifestEntry { filename, hash })
}

fn win_icon(win_dir: &Path, rel: &str, idx: i32, key: &str) -> Option<(PathBuf, i32, String)> {
    let p = win_dir.join(rel);
    p.is_file().then_some((p, idx, key.to_string()))
}

fn resolve_action_native_icon(action: &ActionConfig) -> Option<(PathBuf, i32, String)> {
    let win_dir = env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    match action {
        ActionConfig::LaunchApp { target, .. } => {
            let exe_path = resolve_launch_target_path(target)?;
            let exe_name = exe_path.file_name()?.to_str()?.to_string();
            Some((exe_path, 0, exe_name))
        }
        ActionConfig::Explorer { .. } => win_icon(&win_dir, "explorer.exe", 0, "explorer.exe"),
        ActionConfig::System { operation, .. } => match operation.as_str() {
            "task_manager" => win_icon(&win_dir, r"System32\Taskmgr.exe", 0, "taskmgr.exe"),
            "open_settings" => win_icon(&win_dir, r"ImmersiveControlPanel\SystemSettings.exe", 0, "systemsettings.exe"),
            "search" => win_icon(&win_dir, r"System32\shell32.dll", 22, "win_search"),
            "snip" => win_icon(&win_dir, r"System32\SnippingTool.exe", 0, "snippingtool.exe"),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(windows)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::{AssetManager, Win32WallpaperSource};
    use crate::core::models::DeckItemType;
    use std::sync::Arc;

    #[test]
    fn resolves_windows_system_executable() {
        let resolved = resolve_launch_target_path("notepad.exe");
        assert!(resolved.is_some_and(|p| p.is_file()));
    }

    #[test]
    fn resolves_native_windows_action_icons_and_skips_display_or_opt_out() {
        for action in [
            ActionConfig::Explorer { path: Some("downloads".to_string()) },
            ActionConfig::System { operation: "task_manager".to_string(), page: None },
            ActionConfig::System { operation: "open_settings".to_string(), page: None },
            ActionConfig::System { operation: "search".to_string(), page: None },
        ] {
            assert!(resolve_action_native_icon(&action).is_some_and(|(p, _, _)| p.is_file()));
        }
        assert!(resolve_action_native_icon(&ActionConfig::Display { mode: "panel".to_string(), modes: Vec::new() }).is_none());

        let mgr = AssetManager::new(Arc::new(Win32WallpaperSource), None);
        let mut opt_out = DeckItem {
            id: "x".to_string(), preset: None, page: 0, row: 0, col: 0, row_span: 1, col_span: 1,
            item_type: DeckItemType::Button, label: Some("MGR".to_string()),
            icon: Some(IconSpec::Detailed {
                name: Some("activity".to_string()), active_name: None, asset: None,
                show_label: true, use_app_icon: Some(false),
            }),
            icon_hash: None, action: Some(ActionConfig::System { operation: "task_manager".to_string(), page: None }),
            feedback: None, metrics: Vec::new(), control: None, min: None, max: None,
        };
        assert!(enrich_single_item(&mut opt_out, &mgr).is_none());
    }
}
