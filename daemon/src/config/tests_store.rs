use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::inheritance::fallback_default_profile;
use super::*;
use crate::core::models::Profile;

#[test]
fn profile_store_resolves_case_insensitive_exe_and_fallback() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("default.json"),
        r##"{"schema_version":1,"id":"default","name":"Default","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#FF5A1F"}}"##,
    )
    .expect("write default");
    fs::write(
        dir.path().join("vscode.json"),
        r##"{"schema_version":1,"id":"vscode","name":"VS Code","target_exe":"Code.exe","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#007ACC"}}"##,
    )
    .expect("write vscode");

    let store = ProfileStore::load_from_dir(dir.path()).expect("load store");
    assert_eq!(store.len(), 2);
    assert_eq!(store.resolve_for_exe("code.exe").id, "vscode");
    assert_eq!(store.resolve_for_exe("CODE.EXE").id, "vscode");
    assert_eq!(store.resolve_for_exe("notepad.exe").id, "default");
    assert_eq!(store.manifest_entries().len(), 2);
    assert!(store.custom_asset_filenames().is_empty());
}

#[test]
fn custom_asset_filenames_collects_sorted_unique_image_assets() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("aoe4.json"),
        r##"{"schema_version":1,"id":"aoe4","name":"AoE4","grid":{"rows":2,"cols":4},"theme":{"background_mode":"image","background_asset":"aoe4_bg.png","accent_color":"#D4AF37"}}"##,
    )
    .expect("write aoe4");
    fs::write(
        dir.path().join("solid.json"),
        r##"{"schema_version":1,"id":"solid","name":"Solid","grid":{"rows":2,"cols":4},"theme":{"background_mode":"solid","background_asset":"ignored.png","accent_color":"#111"}}"##,
    )
    .expect("write solid");

    let store = ProfileStore::load_from_dir(dir.path()).expect("load store");
    assert_eq!(store.custom_asset_filenames(), vec!["aoe4_bg.png"]);
}

#[test]
fn rejects_path_traversal_profile_id() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("evil.json"),
        r##"{"schema_version":1,"id":"../evil","name":"Evil","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#000"}}"##,
    )
    .expect("write evil");

    let err = ProfileStore::load_from_dir(dir.path()).expect_err("must reject traversal id");
    assert!(matches!(err, ConfigError::InvalidProfileId(_)));
}

#[test]
fn repo_aoe4_profile_and_custom_asset_load_cleanly() {
    let repo_profiles = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("profiles");
    let store = ProfileStore::load_from_dir(&repo_profiles).expect("load repo profiles");
    let aoe4 = store.get("aoe4").expect("aoe4 profile");
    assert_eq!(aoe4.items.len(), 8);
    assert!(aoe4.sidebar.as_ref().is_some_and(|s| s.visible && s.items.len() == 4));
    if let Some(bg) = aoe4.theme.background_asset.as_ref() {
        assert!(store.custom_asset_filenames().contains(bg));
    }

    for profile in store.profiles.values() {
        for item in &profile.items {
            match &item.action {
                Some(crate::core::models::ActionConfig::Macro { steps }) => {
                    for step in steps {
                        assert!(
                            crate::actions::keys::parse_key(&step.key).is_some(),
                            "unrecognized macro key '{}' in profile '{}'",
                            step.key,
                            profile.id
                        );
                    }
                }
                Some(crate::core::models::ActionConfig::Shortcut { keys }) => {
                    for key in keys {
                        assert!(
                            crate::actions::keys::parse_key(key).is_some(),
                            "unrecognized shortcut key '{}' in profile '{}'",
                            key,
                            profile.id
                        );
                    }
                }
                _ => {}
            }
        }
    }
}

#[test]
fn upsert_and_delete_persist_to_disk_and_protect_default() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("default.json"),
        r##"{"schema_version":1,"id":"default","name":"Default","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#FF5A1F"}}"##,
    )
    .expect("write default");

    let mut store = ProfileStore::load_from_dir(dir.path()).expect("load store");
    let custom = Profile {
        id: "photoshop".to_string(),
        name: "Photoshop".to_string(),
        target_exe: Some("Photoshop.exe".to_string()),
        ..fallback_default_profile()
    };
    let hash = store.upsert(custom).expect("upsert photoshop");
    assert_eq!(hash.len(), 64);
    assert!(dir.path().join("photoshop.json").exists());
    assert_eq!(store.resolve_for_exe("photoshop.exe").id, "photoshop");

    assert!(matches!(store.delete("default"), Err(ConfigError::CannotDeleteDefault)));
    assert!(store.delete("photoshop").expect("delete photoshop"));
    assert!(!dir.path().join("photoshop.json").exists());
    assert_eq!(store.resolve_for_exe("photoshop.exe").id, "default");
}
