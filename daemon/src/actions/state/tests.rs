use super::*;
use crate::core::models::{
    DeckItemType, GridConfig, ItemFeedbackConfig, SidebarConfig, ThemeConfig,
};

fn btn(id: &str, action: ActionConfig) -> DeckItem {
    DeckItem {
        id: id.to_string(),
        preset: None,
        page: 0,
        row: 0,
        col: 0,
        row_span: 1,
        col_span: 1,
        item_type: DeckItemType::Button,
        label: Some(id.to_string()),
        icon: None,
        icon_hash: None,
        action: Some(action),
        feedback: None,
        metrics: Vec::new(),
        control: None,
        min: None,
        max: None,
    }
}

fn test_profile() -> Profile {
    Profile {
        schema_version: 1,
        id: "default".to_string(),
        name: "Default".to_string(),
        target_exe: None,
        target_exes: Vec::new(),
        grid: GridConfig { rows: 2, cols: 4, gap_px: 12 },
        inherit_global_sidebar: true,
        sidebar: Some(SidebarConfig {
            visible: true,
            items: vec![btn(
                "side_mic",
                ActionConfig::Audio {
                    target: "mic".to_string(),
                    target_exe: None,
                    operation: "toggle_mute".to_string(),
                },
            )],
        }),
        idle_mode: None,
        theme: ThemeConfig {
            background_mode: Default::default(),
            background_color: "#111214".to_string(),
            background_asset: None,
            background_hash: None,
            overlay_opacity: 0.55,
            inherit_global_accent: false,
            accent_color: "#FF5A1F".to_string(),
            corner_shape: "squircle".to_string(),
            font_style: "monospace".to_string(),
        },
        items: vec![
            btn("play", ActionConfig::Media { operation: "play_pause".to_string() }),
            btn(
                "audio_out",
                ActionConfig::AudioOutput {
                    operation: "cycle".to_string(),
                    devices: Vec::new(),
                    device: None,
                },
            ),
            btn("project", ActionConfig::Display { mode: "cycle".to_string(), modes: Vec::new() }),
            btn("project_ext", ActionConfig::Display { mode: "extend".to_string(), modes: Vec::new() }),
            btn("exp", ActionConfig::Explorer { path: None }),
            btn(
                "settings",
                ActionConfig::System { operation: "open_settings".to_string(), page: None },
            ),
            btn(
                "bt",
                ActionConfig::Radio {
                    target: "bluetooth".to_string(),
                    operation: "toggle".to_string(),
                },
            ),
        ],
    }
}

#[test]
fn shortens_verbose_windows_audio_names() {
    assert_eq!(
        shorten_audio_device_name("Speakers (Realtek(R) High Definition Audio)"),
        "Speakers (Realtek)"
    );
    assert_eq!(
        shorten_audio_device_name("Headphones (Sony WH-1000XM4 Stereo)"),
        "Headphones (Sony WH-1000XM4)"
    );
}

#[test]
fn paused_is_pressed_and_display_shows_subtitle_while_launchers_default_off() {
    let profile = test_profile();
    assert!(profile_uses_radios(&profile));

    let ctx = ActiveContext {
        exe_name: "explorer.exe".to_string(),
        window_title: "Downloads".to_string(),
        profile_id: "default".to_string(),
        profile_name: "Default".to_string(),
    };
    let audio = SystemAudioState { master_volume_pct: 60, master_muted: false, mic_muted: true };
    let paused_live = LiveSystemSnapshot {
        default_audio_output: Some("Speakers (Realtek(R) High Definition Audio)".to_string()),
        media_playing: Some(false),
        media_title: None,
        media_artist: None,
        display_mode: Some("Extend".to_string()),
        wifi_on: None,
        bluetooth_on: Some(false),
        ..Default::default()
    };

    let resolved = resolve_profile_item_states(&profile, &ctx, audio, &paused_live);
    assert_eq!(resolved["side_mic"].state, ItemVisualState::Danger);
    assert_eq!(resolved["play"].state, ItemVisualState::SubtleActive);
    assert_eq!(resolved["play"].icon_override.as_deref(), Some("pause"));
    assert_eq!(resolved["audio_out"].subtitle.as_deref(), Some("Speakers (Realtek)"));
    assert_eq!(resolved["project"].state, ItemVisualState::Normal);
    assert_eq!(resolved["project"].subtitle.as_deref(), Some("Extend"));
    assert_eq!(resolved["project_ext"].state, ItemVisualState::SubtleActive);
    assert!(!resolved.contains_key("exp"));
    assert_eq!(resolved["bt"].state, ItemVisualState::Normal);
    assert_eq!(resolved["bt"].subtitle.as_deref(), Some("OFF"));

    let playing_live = LiveSystemSnapshot { media_playing: Some(true), ..paused_live };
    let resolved_playing = resolve_profile_item_states(&profile, &ctx, audio, &playing_live);
    assert!(!resolved_playing.contains_key("play"));
}

#[test]
fn per_item_json_feedback_overrides_pressed_and_subtitle_behavior() {
    let mut profile = test_profile();
    for item in &mut profile.items {
        if item.id == "exp" || item.id == "settings" {
            item.feedback = Some(ItemFeedbackConfig {
                active_state: Some(ActiveStyleConfig::Subtle),
                show_subtitle: None,
            });
        }
        if item.id == "audio_out" {
            item.feedback = Some(ItemFeedbackConfig {
                active_state: None,
                show_subtitle: Some(false),
            });
        }
    }

    let live = LiveSystemSnapshot {
        default_audio_output: Some("USB Audio".to_string()),
        ..LiveSystemSnapshot::default()
    };

    let explorer_ctx = ActiveContext {
        exe_name: "explorer.exe".to_string(),
        window_title: "Downloads".to_string(),
        ..ActiveContext::default()
    };
    let res_exp = resolve_profile_item_states(&profile, &explorer_ctx, SystemAudioState::default(), &live);
    assert_eq!(res_exp["exp"].state, ItemVisualState::SubtleActive);
    assert!(!res_exp.contains_key("audio_out"));

    let settings_ctx = ActiveContext {
        exe_name: "ApplicationFrameHost.exe".to_string(),
        window_title: "Configuración".to_string(),
        ..ActiveContext::default()
    };
    let res_settings =
        resolve_profile_item_states(&profile, &settings_ctx, SystemAudioState::default(), &live);
    assert_eq!(res_settings["settings"].state, ItemVisualState::SubtleActive);
}

#[test]
fn browser_nav_items_disable_when_history_unavailable() {
    let mut profile = test_profile();
    profile.items.push(btn("back_sc", ActionConfig::Shortcut { keys: vec!["Alt".into(), "Left".into()] }));
    profile.items.push(btn("fwd_sys", ActionConfig::System { operation: "browser_forward".into(), page: None }));
    assert!(profile_uses_browser_nav(&profile));

    let live_none = LiveSystemSnapshot {
        browser_can_back: Some(false),
        browser_can_forward: Some(true),
        ..Default::default()
    };
    let resolved = resolve_profile_item_states(&profile, &ActiveContext::default(), SystemAudioState::default(), &live_none);
    assert_eq!(resolved["back_sc"].state, ItemVisualState::Disabled);
    assert!(!resolved.contains_key("fwd_sys"));
}
