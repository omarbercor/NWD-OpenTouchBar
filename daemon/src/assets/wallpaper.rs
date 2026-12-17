use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ExtendedColorType, ImageEncoder, ImageReader};

use super::{sha256_hex, EncodedAsset};

const DEFAULT_WIDTH: u32 = 1024;
const DEFAULT_HEIGHT: u32 = 600;
const JPEG_QUALITY: u8 = 82;

/// Lightweight metadata fingerprint for detecting wallpaper changes without decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFingerprint {
    pub path: PathBuf,
    pub modified_secs: u64,
    pub len: u64,
}

/// Abstraction over how the current desktop wallpaper file path is located.
pub trait WallpaperSource: Send + Sync {
    fn current_wallpaper_path(&self) -> Option<PathBuf>;
}

pub(super) fn clamp_dimensions(w: u32, h: u32) -> (u32, u32) {
    let cw = if w == 0 { DEFAULT_WIDTH } else { w.clamp(320, 2560) };
    let ch = if h == 0 { DEFAULT_HEIGHT } else { h.clamp(240, 2560) };
    (cw, ch)
}

pub(super) fn read_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let modified_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Some(FileFingerprint { path: path.to_path_buf(), modified_secs, len: meta.len() })
}

pub(super) fn read_raw_png(assets_dir: Option<&Path>, filename: &str) -> Result<Option<EncodedAsset>> {
    let Some(path) = assets_dir.map(|d| d.join(filename)).filter(|p| p.exists()) else {
        return Ok(None);
    };
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Some(EncodedAsset {
        filename: filename.to_string(),
        content_type: "image/png",
        sha256: sha256_hex(&bytes),
        bytes,
    }))
}

pub(super) fn encode_resized_jpeg(filename: &str, path: &Path, w: u32, h: u32) -> Result<EncodedAsset> {
    let raw = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let decoded = ImageReader::new(Cursor::new(&raw))
        .with_guessed_format()
        .context("guessing wallpaper format")?
        .decode()
        .with_context(|| format!("decoding image {}", path.display()))?;

    let resized = decoded.resize_to_fill(w, h, FilterType::Triangle);
    let rgb = resized.to_rgb8();

    let mut jpeg_bytes = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut jpeg_bytes, JPEG_QUALITY);
    encoder
        .write_image(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
        .context("encoding JPEG asset")?;

    Ok(EncodedAsset {
        filename: filename.to_string(),
        content_type: "image/jpeg",
        sha256: sha256_hex(&jpeg_bytes),
        bytes: jpeg_bytes,
    })
}

#[cfg(windows)]
mod platform {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;

    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };

    use super::WallpaperSource;

    /// Reads the active Windows desktop wallpaper path via Win32 `SPI_GETDESKWALLPAPER`.
    #[derive(Debug, Default)]
    pub struct Win32WallpaperSource;

    impl WallpaperSource for Win32WallpaperSource {
        fn current_wallpaper_path(&self) -> Option<PathBuf> {
            let mut buf = vec![0u16; 1024];
            let ok = unsafe {
                SystemParametersInfoW(
                    SPI_GETDESKWALLPAPER,
                    buf.len() as u32,
                    Some(buf.as_mut_ptr().cast()),
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                )
            }
            .is_ok();

            if ok {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                if len > 0 {
                    let path = PathBuf::from(OsString::from_wide(&buf[..len]));
                    if path.exists() {
                        return Some(path);
                    }
                }
            }

            if let Ok(appdata) = std::env::var("APPDATA") {
                let transcoded = PathBuf::from(appdata)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Themes")
                    .join("TranscodedWallpaper");
                if transcoded.exists() {
                    return Some(transcoded);
                }
            }
            None
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::path::PathBuf;
    use super::WallpaperSource;

    #[derive(Debug, Default)]
    pub struct Win32WallpaperSource;

    impl WallpaperSource for Win32WallpaperSource {
        fn current_wallpaper_path(&self) -> Option<PathBuf> {
            None
        }
    }
}

pub use platform::Win32WallpaperSource;
