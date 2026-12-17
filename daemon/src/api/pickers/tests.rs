use super::*;

#[test]
fn extracts_exe_from_display_icon_formats() {
    assert_eq!(
        extract_exe_from_display_icon(r#""C:\Program Files\App\app.exe",0"#),
        Some(r"C:\Program Files\App\app.exe".to_string())
    );
    assert_eq!(
        extract_exe_from_display_icon(r"C:\Program Files\Mozilla Firefox\firefox.exe,0"),
        Some(r"C:\Program Files\Mozilla Firefox\firefox.exe".to_string())
    );
    assert_eq!(extract_exe_from_display_icon(r"C:\icon.ico"), None);
}

#[test]
fn installed_apps_scan_runs_cleanly() {
    let apps = list_installed_apps();
    for app in &apps {
        assert!(!app.name.is_empty());
        assert!(app.exe_name.to_ascii_lowercase().ends_with(".exe"));
    }
}
