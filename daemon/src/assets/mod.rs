pub mod favicons;
pub mod icons;
pub mod launch_icons;
mod wallpaper;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::{bail, Context, Result};
use image::ImageReader;
use sha2::{Digest, Sha256};

use crate::core::protocol::AssetManifestEntry;

pub use wallpaper::{FileFingerprint, WallpaperSource, Win32WallpaperSource};

/// Canonical virtual filename for the synced Windows desktop wallpaper.
pub const DESKTOP_WALLPAPER_ASSET: &str = "desktop_wallpaper.jpg";

/// Validates an asset filename against path traversal and unsafe characters.
pub fn is_valid_asset_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 96
        && !name.starts_with('.')
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

/// Resized, encoded asset payload ready for authenticated HTTP streaming.
#[derive(Debug, Clone)]
pub struct EncodedAsset {
    pub filename: String,
    pub content_type: &'static str,
    pub sha256: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone)]
struct CachedAsset {
    fingerprint: FileFingerprint,
    encoded: EncodedAsset,
}

/// Reads, resizes, encodes, and caches tablet-sized image assets.
pub struct AssetManager {
    wallpaper_source: Arc<dyn WallpaperSource>,
    assets_dir: Option<PathBuf>,
    cache: RwLock<HashMap<(String, u32, u32), CachedAsset>>,
    icon_cache: RwLock<HashMap<String, EncodedAsset>>,
}

impl AssetManager {
    pub fn new(wallpaper_source: Arc<dyn WallpaperSource>, assets_dir: Option<PathBuf>) -> Self {
        Self {
            wallpaper_source,
            assets_dir,
            cache: RwLock::new(HashMap::new()),
            icon_cache: RwLock::new(HashMap::new()),
        }
    }

    /// Extracts and caches an executable's PNG icon, returning `(filename, sha256)`.
    pub fn ensure_app_icon(&self, exe_name: &str, exe_path: &Path) -> Option<(String, String)> {
        self.ensure_indexed_icon(exe_name, exe_path, 0)
    }

    /// Extracts and caches a PNG icon at `icon_index` from a `.exe`/`.dll`, returning `(filename, sha256)`.
    pub fn ensure_indexed_icon(
        &self,
        key_name: &str,
        path: &Path,
        icon_index: i32,
    ) -> Option<(String, String)> {
        let filename = icons::app_icon_filename(key_name);
        if let Some(existing) = self.icon_cache.read().ok().and_then(|g| g.get(&filename).cloned()) {
            return Some((existing.filename, existing.sha256));
        }
        let png_bytes = icons::extract_icon_at_index_png(path, icon_index)?;
        let sha256 = sha256_hex(&png_bytes);
        let asset = EncodedAsset {
            filename: filename.clone(),
            content_type: "image/png",
            sha256: sha256.clone(),
            bytes: png_bytes,
        };
        if let Ok(mut guard) = self.icon_cache.write() {
            guard.insert(filename.clone(), asset);
        }
        Some((filename, sha256))
    }

    /// Returns a cached `(filename, sha256)` for `appicon_*`, loading from disk if present.
    pub fn get_cached_icon_entry(&self, filename: &str) -> Option<(String, String)> {
        if !is_valid_asset_filename(filename) {
            return None;
        }
        if let Some(existing) = self.icon_cache.read().ok().and_then(|g| g.get(filename).cloned()) {
            return Some((existing.filename, existing.sha256));
        }
        let path = self.assets_dir.as_ref()?.join(filename);
        let bytes = fs::read(path).ok()?;
        let sha256 = sha256_hex(&bytes);
        let asset = EncodedAsset {
            filename: filename.to_string(),
            content_type: "image/png",
            sha256: sha256.clone(),
            bytes,
        };
        if let Ok(mut guard) = self.icon_cache.write() {
            guard.insert(filename.to_string(), asset);
        }
        Some((filename.to_string(), sha256))
    }

    /// Persists a generated PNG icon (e.g., fetched site favicon) and caches it in memory.
    pub fn save_icon_png(&self, filename: &str, png_bytes: Vec<u8>) -> Option<(String, String)> {
        if !is_valid_asset_filename(filename) || png_bytes.is_empty() {
            return None;
        }
        if let Some(dir) = &self.assets_dir {
            let _ = fs::create_dir_all(dir);
            let _ = fs::write(dir.join(filename), &png_bytes);
        }
        let sha256 = sha256_hex(&png_bytes);
        let asset = EncodedAsset {
            filename: filename.to_string(),
            content_type: "image/png",
            sha256: sha256.clone(),
            bytes: png_bytes,
        };
        if let Ok(mut guard) = self.icon_cache.write() {
            guard.insert(filename.to_string(), asset);
        }
        Some((filename.to_string(), sha256))
    }

    /// Returns the lightweight metadata fingerprint of the current desktop wallpaper.
    pub fn wallpaper_fingerprint(&self) -> Option<FileFingerprint> {
        wallpaper::read_fingerprint(&self.wallpaper_source.current_wallpaper_path()?)
    }

    /// Ensures a named asset for `(w, h)` is encoded and returns its manifest entry.
    pub fn asset_manifest_entry(&self, filename: &str, target_w: u32, target_h: u32) -> Option<AssetManifestEntry> {
        let asset = self.get_asset(filename, target_w, target_h).ok()??;
        Some(AssetManifestEntry { filename: asset.filename, hash: asset.sha256 })
    }

    /// Ensures the desktop wallpaper for `(w, h)` is encoded and returns its manifest entry.
    pub fn desktop_wallpaper_manifest_entry(&self, target_w: u32, target_h: u32) -> Option<AssetManifestEntry> {
        self.asset_manifest_entry(DESKTOP_WALLPAPER_ASSET, target_w, target_h)
    }

    /// Returns sorted custom asset filenames present in `assets_dir`.
    pub fn list_custom_assets(&self) -> Vec<String> {
        let Some(dir) = &self.assets_dir else { return Vec::new() };
        let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| is_valid_asset_filename(n) && n != DESKTOP_WALLPAPER_ASSET && !n.starts_with("appicon_"))
            .collect();
        names.sort();
        names
    }

    /// Validates and writes an uploaded custom image asset to `assets_dir`.
    pub fn save_custom_asset(&self, filename: &str, bytes: &[u8]) -> Result<String> {
        if !is_valid_asset_filename(filename)
            || filename == DESKTOP_WALLPAPER_ASSET
            || filename.starts_with("appicon_")
        {
            bail!("invalid custom asset filename '{filename}'");
        }
        let Some(dir) = &self.assets_dir else { bail!("custom assets directory is not configured") };
        ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .context("guessing uploaded image format")?
            .decode()
            .context("decoding uploaded image")?;

        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        let target = dir.join(filename);
        fs::write(&target, bytes).with_context(|| format!("writing {}", target.display()))?;
        if let Ok(mut guard) = self.cache.write() {
            guard.retain(|(name, _, _), _| name != filename);
        }
        Ok(filename.to_string())
    }

    /// Loads or returns a cached resized asset for the target screen dimensions.
    pub fn get_asset(&self, filename: &str, target_w: u32, target_h: u32) -> Result<Option<EncodedAsset>> {
        if !is_valid_asset_filename(filename) {
            bail!("invalid asset filename '{filename}'");
        }
        if filename.starts_with("appicon_") {
            let _ = self.get_cached_icon_entry(filename);
            return Ok(self.icon_cache.read().ok().and_then(|g| g.get(filename).cloned()));
        }
        if filename.starts_with("icon_") && filename.to_ascii_lowercase().ends_with(".png") {
            return wallpaper::read_raw_png(self.assets_dir.as_deref(), filename);
        }
        let (w, h) = wallpaper::clamp_dimensions(target_w, target_h);
        let source_path = if filename == DESKTOP_WALLPAPER_ASSET {
            self.wallpaper_source.current_wallpaper_path()
        } else {
            self.assets_dir.as_ref().map(|dir| dir.join(filename)).filter(|p| p.exists())
        };
        let Some(path) = source_path else { return Ok(None) };
        let Some(fp) = wallpaper::read_fingerprint(&path) else { return Ok(None) };

        let key = (filename.to_string(), w, h);
        if let Ok(guard) = self.cache.read() {
            if let Some(cached) = guard.get(&key).filter(|c| c.fingerprint == fp) {
                return Ok(Some(cached.encoded.clone()));
            }
        }
        let encoded = wallpaper::encode_resized_jpeg(filename, &path, w, h)?;
        if let Ok(mut guard) = self.cache.write() {
            guard.insert(key, CachedAsset { fingerprint: fp, encoded: encoded.clone() });
        }
        Ok(Some(encoded))
    }
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}
