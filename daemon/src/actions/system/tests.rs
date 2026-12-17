use std::path::PathBuf;

use super::*;

#[test]
fn validates_settings_pages_against_injection() {
    assert_eq!(build_settings_uri(None).unwrap(), "ms-settings:");
    assert_eq!(build_settings_uri(Some("bluetooth")).unwrap(), "ms-settings:bluetooth");
    assert!(build_settings_uri(Some("sound & calc")).is_err());
    assert!(build_settings_uri(Some("foo\"bar")).is_err());
}

#[test]
fn validates_http_and_https_urls() {
    assert_eq!(
        validate_http_url("https://phoenixdeck.local/docs").unwrap(),
        "https://phoenixdeck.local/docs"
    );
    assert!(validate_http_url("file:///C:/Windows/win.ini").is_err());
    assert!(validate_http_url("javascript:alert(1)").is_err());
    assert!(validate_http_url("https://bad url").is_err());
}

#[test]
fn resolves_explorer_aliases_and_explicit_paths() {
    assert_eq!(resolve_explorer_target(None, Some("C:\\Users\\demo")).unwrap(), None);
    assert_eq!(
        resolve_explorer_target(Some("downloads"), Some("C:\\Users\\demo")).unwrap(),
        Some(PathBuf::from("C:\\Users\\demo").join("Downloads"))
    );
    assert_eq!(
        resolve_explorer_target(Some("O:\\Desarrollo"), None).unwrap(),
        Some(PathBuf::from("O:\\Desarrollo"))
    );
    assert!(resolve_explorer_target(Some("bad\npath"), None).is_err());
}

#[test]
fn validates_launch_targets_and_rejects_bad_ops() {
    let (prog, exe) = validate_launch_target("C:\\Tools\\spotify.exe").unwrap();
    assert_eq!(prog, "C:\\Tools\\spotify.exe");
    assert_eq!(exe, "spotify.exe");
    assert!(validate_launch_target("").is_err());
    assert!(execute_display_action("invalid", &[]).is_err());
    assert!(execute_power_action("invalid").is_err());
}

#[test]
fn resolves_next_display_mode_for_cycle() {
    assert_eq!(resolve_next_display_mode(None, &[]), "extend");
    assert_eq!(resolve_next_display_mode(Some("extend"), &[]), "internal");
    assert_eq!(resolve_next_display_mode(Some("clone"), &[]), "extend");

    let custom = vec!["extend".to_string(), "bad_mode".to_string(), "internal".to_string()];
    assert_eq!(resolve_next_display_mode(Some("extend"), &custom), "internal");
    assert_eq!(resolve_next_display_mode(Some("internal"), &custom), "extend");
    assert_eq!(resolve_next_display_mode(Some("clone"), &custom), "extend");
}
