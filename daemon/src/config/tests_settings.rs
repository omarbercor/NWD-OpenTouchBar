use std::fs;

use tempfile::TempDir;

use super::inheritance::fallback_default_profile;
use super::*;
use crate::actions::state::resolve_profile_item_states;
use crate::core::models::{
    resolve_effective_profile, ActionConfig, ActiveContext, DeckItem, DeckItemType,
    LiveSystemSnapshot, SystemAudioState,
};

#[test]
fn config_persists_generated_token() {
    let dir = TempDir::new().expect("temp dir");
    let (first, created_first, _) = AppConfig::load_or_create(dir.path()).expect("create cfg");
    assert!(created_first);
    assert_eq!(first.pairing_token.len(), 64);

    let (second, created_second, _) = AppConfig::load_or_create(dir.path()).expect("reload cfg");
    assert!(!created_second);
    assert_eq!(first.pairing_token, second.pairing_token);
    assert_eq!(second.telemetry_thresholds.gpu_temp_c.warn, 65.0);
    assert_eq!(second.telemetry_thresholds.gpu_temp_c.danger, 80.0);
}

#[test]
fn legacy_config_defaults_telemetry_and_save_persists_updates() {
    let dir = TempDir::new().expect("temp dir");
    let cfg_path = dir.path().join("config.json");
    fs::write(
        &cfg_path,
        r#"{"bind_addr":"127.0.0.1:9120","pairing_token":"abc","poll_interval_ms":350}"#,
    )
    .expect("write legacy cfg");

    let (mut cfg, created, _) = AppConfig::load_or_create(dir.path()).expect("load legacy cfg");
    assert!(!created);
    assert_eq!(cfg.telemetry_thresholds.gpu_temp_c.warn, 65.0);
    assert_eq!(cfg.telemetry_thresholds.gpu_temp_c.danger, 80.0);

    cfg.telemetry_thresholds.gpu_temp_c.warn = 70.0;
    cfg.telemetry_thresholds.gpu_temp_c.danger = 85.0;
    cfg.save(&cfg_path).expect("save updated cfg");

    let (reloaded, _, _) = AppConfig::load_or_create(dir.path()).expect("reload updated cfg");
    assert_eq!(reloaded.telemetry_thresholds.gpu_temp_c.warn, 70.0);
    assert_eq!(reloaded.telemetry_thresholds.gpu_temp_c.danger, 85.0);
}

#[test]
fn constant_time_eq_checks_exact_match() {
    assert!(constant_time_eq(b"secret_token", b"secret_token"));
    assert!(!constant_time_eq(b"secret_token", b"secret_tokeN"));
    assert!(!constant_time_eq(b"short", b"longer_token"));
}

#[test]
fn resolve_effective_profile_inherits_or_overrides_global_sidebar() {
    let mut globals = GlobalDefaults::default();
    globals.default_sidebar.items[0].label = Some("GLOBAL MIC".to_string());

    let mut inheriting = fallback_default_profile();
    inheriting.inherit_global_sidebar = true;
    inheriting.sidebar = None;
    let eff1 = resolve_effective_profile(&inheriting, &globals);
    assert_eq!(
        eff1.sidebar.as_ref().and_then(|s| s.items[0].label.as_deref()),
        Some("GLOBAL MIC")
    );

    let mut custom_prof = fallback_default_profile();
    custom_prof.inherit_global_sidebar = false;
    custom_prof.sidebar = Some(crate::core::models::SidebarConfig {
        visible: true,
        items: Vec::new(),
    });
    let eff2 = resolve_effective_profile(&custom_prof, &globals);
    assert!(eff2.sidebar.is_some_and(|s| s.items.is_empty()));
}

#[test]
fn resolve_effective_profile_hydrates_preset_and_shows_live_subtitle() {
    let globals = GlobalDefaults::default();
    let mut prof = fallback_default_profile();
    prof.items.push(DeckItem {
        id: "preset_audio".to_string(),
        preset: Some("win_audio_output".to_string()),
        page: 0, row: 0, col: 0, row_span: 1, col_span: 1,
        item_type: DeckItemType::Button,
        label: None, icon: None, icon_hash: None, action: None, feedback: None,
        metrics: Vec::new(), control: None, min: None, max: None,
    });

    let eff = resolve_effective_profile(&prof, &globals);
    let item = &eff.items[0];
    assert_eq!(item.label.as_deref(), Some("AUDIO OUT"));
    assert!(matches!(item.action, Some(ActionConfig::AudioOutput { ref operation, .. }) if operation == "cycle"));

    let states = resolve_profile_item_states(
        &eff,
        &ActiveContext::default(),
        SystemAudioState::default(),
        &LiveSystemSnapshot {
            default_audio_output: Some("Headphones (High Definition Audio)".to_string()),
            ..Default::default()
        },
    );
    assert_eq!(
        states.get("preset_audio").and_then(|s| s.subtitle.as_deref()),
        Some("Headphones")
    );
}

#[test]
fn resolve_effective_profile_inherits_or_overrides_global_accent() {
    let mut globals = GlobalDefaults::default();
    globals.accent_color = "#38BDF8".to_string();

    let mut flag_prof = fallback_default_profile();
    flag_prof.theme.inherit_global_accent = true;
    flag_prof.theme.accent_color = "#FF5A1F".to_string();
    assert_eq!(resolve_effective_profile(&flag_prof, &globals).theme.accent_color, "#38BDF8");

    let mut keyword_prof = fallback_default_profile();
    keyword_prof.theme.inherit_global_accent = false;
    keyword_prof.theme.accent_color = "global".to_string();
    assert_eq!(resolve_effective_profile(&keyword_prof, &globals).theme.accent_color, "#38BDF8");

    let mut custom_prof = fallback_default_profile();
    custom_prof.theme.inherit_global_accent = false;
    custom_prof.theme.accent_color = "#22C55E".to_string();
    assert_eq!(resolve_effective_profile(&custom_prof, &globals).theme.accent_color, "#22C55E");
}
