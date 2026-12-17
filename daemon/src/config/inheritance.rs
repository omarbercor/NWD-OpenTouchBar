use std::collections::BTreeSet;

use sha2::{Digest, Sha256};

use crate::assets::DESKTOP_WALLPAPER_ASSET;
use crate::core::models::{
    resolve_effective_profile, BackgroundMode, DeckItem, GlobalDefaults, GridConfig, IconSpec,
    IdleModeConfig, Profile, ThemeConfig,
};
use crate::core::protocol::ManifestEntry;

use super::ProfileStore;

impl ProfileStore {
    /// Returns sorted unique custom background and icon asset filenames across profiles and globals.
    pub fn custom_asset_filenames(&self) -> Vec<String> {
        self.custom_asset_filenames_with_globals(&GlobalDefaults::default())
    }

    /// Returns sorted unique custom asset filenames across all profiles and `globals.default_sidebar`.
    pub fn custom_asset_filenames_with_globals(&self, globals: &GlobalDefaults) -> Vec<String> {
        let mut names = BTreeSet::new();
        for profile in self.profiles.values() {
            if profile.theme.background_mode == BackgroundMode::Image {
                if let Some(asset) = &profile.theme.background_asset {
                    let trimmed = asset.trim();
                    if !trimmed.is_empty() && trimmed != DESKTOP_WALLPAPER_ASSET {
                        names.insert(trimmed.to_string());
                    }
                }
            }
            collect_item_assets(
                &mut names,
                profile.items.iter().chain(profile.sidebar.iter().flat_map(|s| s.items.iter())),
            );
        }
        collect_item_assets(&mut names, globals.default_sidebar.items.iter());
        names.into_iter().collect()
    }

    /// Returns manifest entries hashed from each resolved effective profile (including global defaults).
    pub fn manifest_entries_with_globals(&self, globals: &GlobalDefaults) -> Vec<ManifestEntry> {
        let mut entries: Vec<ManifestEntry> = self
            .profiles
            .values()
            .map(|raw| {
                let effective = resolve_effective_profile(raw, globals);
                let json = serde_json::to_vec(&effective).unwrap_or_default();
                let hash = hex::encode(Sha256::digest(&json));
                ManifestEntry { id: raw.id.clone(), hash }
            })
            .collect();
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        entries
    }
}

fn collect_item_assets<'a>(names: &mut BTreeSet<String>, items: impl Iterator<Item = &'a DeckItem>) {
    for item in items {
        if let Some(IconSpec::Detailed { asset: Some(a), .. }) = &item.icon {
            let trimmed = a.trim();
            if !trimmed.is_empty() {
                names.insert(trimmed.to_string());
            }
        }
    }
}

pub(super) fn fallback_default_profile() -> Profile {
    Profile {
        schema_version: 1,
        id: "default".to_string(),
        name: "Desktop Default".to_string(),
        target_exe: None,
        target_exes: Vec::new(),
        grid: GridConfig { rows: 2, cols: 4, gap_px: 12 },
        inherit_global_sidebar: true,
        sidebar: None,
        idle_mode: Some(IdleModeConfig { renderer: "braun_clock".to_string(), after_seconds: 300 }),
        theme: ThemeConfig {
            background_mode: BackgroundMode::DesktopWallpaper,
            background_color: "#111214".to_string(),
            background_asset: Some("desktop_wallpaper.jpg".to_string()),
            background_hash: None,
            overlay_opacity: 0.55,
            inherit_global_accent: true,
            accent_color: "#FF5A1F".to_string(),
            corner_shape: "squircle".to_string(),
            font_style: "monospace".to_string(),
        },
        items: Vec::new(),
    }
}
