use super::*;
use image::RgbImage;
use tempfile::TempDir;

struct StaticWallpaper(PathBuf);

impl WallpaperSource for StaticWallpaper {
    fn current_wallpaper_path(&self) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

#[test]
fn validates_asset_filenames_against_traversal() {
    assert!(is_valid_asset_filename("desktop_wallpaper.jpg"));
    assert!(is_valid_asset_filename("aoe4-bg_01.png"));
    assert!(!is_valid_asset_filename(""));
    assert!(!is_valid_asset_filename(".hidden"));
    assert!(!is_valid_asset_filename("../secret.jpg"));
    assert!(!is_valid_asset_filename("sub/file.jpg"));
    assert!(!is_valid_asset_filename("sub\\file.jpg"));
}

#[test]
fn resizes_and_caches_desktop_wallpaper_as_jpeg() {
    let dir = TempDir::new().expect("temp dir");
    let src_path = dir.path().join("wall.png");
    let img = RgbImage::from_fn(320, 200, |x, y| {
        image::Rgb([(x % 255) as u8, (y % 255) as u8, 128])
    });
    img.save(&src_path).expect("save png");

    let mgr = AssetManager::new(Arc::new(StaticWallpaper(src_path)), None);
    let first = mgr
        .get_asset(DESKTOP_WALLPAPER_ASSET, 640, 360)
        .expect("encode asset")
        .expect("asset present");
    assert_eq!(first.content_type, "image/jpeg");
    assert!(first.bytes.starts_with(&[0xFF, 0xD8]));

    let second = mgr
        .get_asset(DESKTOP_WALLPAPER_ASSET, 640, 360)
        .expect("cached asset")
        .expect("asset present");
    assert_eq!(first.sha256, second.sha256);
}

#[test]
fn saves_validates_and_lists_custom_assets() {
    let dir = TempDir::new().expect("temp dir");
    let assets_dir = dir.path().join("assets");
    let mgr = AssetManager::new(
        Arc::new(StaticWallpaper(dir.path().join("none.png"))),
        Some(assets_dir),
    );

    let mut png_buf = Vec::new();
    let img = RgbImage::from_fn(32, 32, |_, _| image::Rgb([20, 40, 80]));
    img.write_to(&mut Cursor::new(&mut png_buf), image::ImageFormat::Png)
        .expect("encode png");

    let saved = mgr.save_custom_asset("custom_bg.png", &png_buf).expect("save custom asset");
    assert_eq!(saved, "custom_bg.png");
    assert_eq!(mgr.list_custom_assets(), vec!["custom_bg.png"]);

    assert!(mgr.save_custom_asset("../evil.png", &png_buf).is_err());
    assert!(mgr.save_custom_asset("bad.png", b"not-an-image").is_err());

    mgr.save_custom_asset("icon_lucide_gamepad.png", &png_buf).expect("save png icon");
    let icon = mgr
        .get_asset("icon_lucide_gamepad.png", 1024, 600)
        .expect("read png icon")
        .expect("icon present");
    assert_eq!(icon.content_type, "image/png");
    assert!(icon.bytes.starts_with(&[0x89, b'P', b'N', b'G']));
}
