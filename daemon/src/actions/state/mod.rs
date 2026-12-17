mod browser_nav;
mod platform;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use browser_nav::is_firefox_family;
use crate::actions::system::validate_launch_target;
use crate::core::models::{
    ActionConfig, ActiveContext, ActiveStyleConfig, DeckItem, ItemState, ItemVisualState,
    LiveSystemSnapshot, Profile, SystemAudioState,
};

pub use platform::{read_display_topology_key, read_live_snapshot};

/// Returns `true` if `profile` contains any `radio` toggle item in its grid or sidebar.
pub fn profile_uses_radios(profile: &Profile) -> bool {
    let is_radio = |i: &DeckItem| matches!(i.action, Some(ActionConfig::Radio { .. }));
    profile.items.iter().any(is_radio)
        || profile.sidebar.as_ref().is_some_and(|s| s.items.iter().any(is_radio))
}

/// Returns `true` if `profile` contains browser Back/Forward actions (`browser_back`/`Alt+Left`).
pub fn profile_uses_browser_nav(profile: &Profile) -> bool {
    let is_nav = |i: &DeckItem| match &i.action {
        Some(ActionConfig::System { operation, .. }) => {
            matches!(operation.trim().to_ascii_lowercase().as_str(), "browser_back" | "browser_forward")
        }
        Some(ActionConfig::Shortcut { keys }) => {
            is_shortcut_pair(keys, "alt", "left") || is_shortcut_pair(keys, "alt", "right")
        }
        _ => false,
    };
    profile.items.iter().any(is_nav)
        || profile.sidebar.as_ref().is_some_and(|s| s.items.iter().any(is_nav))
}

fn is_shortcut_pair(keys: &[String], a: &str, b: &str) -> bool {
    keys.len() == 2 && keys[0].eq_ignore_ascii_case(a) && keys[1].eq_ignore_ascii_case(b)
}

/// Shortens noisy Windows endpoint names so they fit cleanly on a 1-line button subtitle.
pub fn shorten_audio_device_name(full_name: &str) -> String {
    let mut cleaned = full_name.trim().to_string();
    for noise in ["(R)", "(TM)", "High Definition Audio", "Hands-Free AG Audio", "Stereo"] {
        cleaned = cleaned.replace(noise, "");
    }
    cleaned = cleaned.replace("( ", "(").replace(" )", ")").replace("()", "");
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim();
    if trimmed.is_empty() { full_name.trim().to_string() } else { trimmed.to_string() }
}

/// Computes dynamic visual states and subtitles for all items in a profile.
pub fn resolve_profile_item_states(
    profile: &Profile,
    ctx: &ActiveContext,
    audio: SystemAudioState,
    live: &LiveSystemSnapshot,
) -> BTreeMap<String, ItemState> {
    let mut out = BTreeMap::new();
    let all_items = profile.items.iter().chain(profile.sidebar.iter().flat_map(|s| s.items.iter()));
    for item in all_items {
        if let Some(resolved) = resolve_item_state(item, ctx, audio, live) {
            if resolved.state != ItemVisualState::Normal
                || resolved.subtitle.is_some()
                || resolved.icon_override.is_some()
            {
                out.insert(item.id.clone(), resolved);
            }
        }
    }
    out
}

#[derive(Default)]
struct EvaluatedActionState {
    disabled: bool,
    is_active: bool,
    default_active_style: ActiveStyleConfig,
    raw_subtitle: Option<String>,
    default_show_subtitle: bool,
    icon_override: Option<String>,
}

fn eval_flag(is_active: bool) -> EvaluatedActionState {
    EvaluatedActionState { is_active, ..Default::default() }
}

fn resolve_item_state(
    item: &DeckItem,
    ctx: &ActiveContext,
    audio: SystemAudioState,
    live: &LiveSystemSnapshot,
) -> Option<ItemState> {
    let eval = evaluate_action(item.action.as_ref()?, ctx, audio, live)?;
    if eval.disabled {
        return Some(ItemState {
            state: ItemVisualState::Disabled,
            subtitle: None,
            icon_override: None,
        });
    }
    let fb = item.feedback.as_ref();
    let active_style = fb.and_then(|f| f.active_state).unwrap_or(eval.default_active_style);
    let show_subtitle = fb.and_then(|f| f.show_subtitle).unwrap_or(eval.default_show_subtitle);
    let state = if eval.is_active {
        match active_style {
            ActiveStyleConfig::None => ItemVisualState::Normal,
            ActiveStyleConfig::Subtle => ItemVisualState::SubtleActive,
            ActiveStyleConfig::Accent => ItemVisualState::Active,
            ActiveStyleConfig::Danger => ItemVisualState::Danger,
        }
    } else {
        ItemVisualState::Normal
    };
    Some(ItemState {
        state,
        subtitle: show_subtitle.then_some(eval.raw_subtitle).flatten(),
        icon_override: eval.icon_override,
    })
}

fn evaluate_action(
    action: &ActionConfig,
    ctx: &ActiveContext,
    audio: SystemAudioState,
    live: &LiveSystemSnapshot,
) -> Option<EvaluatedActionState> {
    match action {
        ActionConfig::Audio { target, .. } => {
            let muted = match target.trim().to_ascii_lowercase().as_str() {
                "master" => audio.master_muted,
                "mic" => audio.mic_muted,
                _ => false,
            };
            Some(EvaluatedActionState { is_active: muted, default_active_style: ActiveStyleConfig::Danger, ..Default::default() })
        }
        ActionConfig::AudioOutput { .. } => Some(EvaluatedActionState {
            raw_subtitle: live.default_audio_output.as_deref().map(shorten_audio_device_name),
            default_show_subtitle: true,
            ..Default::default()
        }),
        ActionConfig::Media { operation } if operation.eq_ignore_ascii_case("play_pause") => {
            let is_paused = live.media_playing == Some(false);
            Some(EvaluatedActionState {
                is_active: is_paused,
                default_active_style: ActiveStyleConfig::Subtle,
                icon_override: is_paused.then(|| "pause".to_string()),
                ..Default::default()
            })
        }
        ActionConfig::Display { mode, .. } => {
            let norm = mode.trim().to_ascii_lowercase();
            let is_panel_or_cycle = norm == "panel" || norm == "cycle";
            let is_active = display_mode_label(&norm).is_some_and(|lbl| live.display_mode.as_deref() == Some(lbl));
            Some(EvaluatedActionState {
                is_active,
                default_active_style: if is_panel_or_cycle { ActiveStyleConfig::None } else { ActiveStyleConfig::Subtle },
                raw_subtitle: live.display_mode.clone(),
                default_show_subtitle: is_panel_or_cycle,
                ..Default::default()
            })
        }
        ActionConfig::Radio { target, .. } => {
            let on_opt = match target.trim().to_ascii_lowercase().as_str() {
                "wifi" | "wi-fi" => live.wifi_on,
                "bluetooth" | "bt" => live.bluetooth_on,
                _ => None,
            }?;
            Some(EvaluatedActionState {
                is_active: on_opt,
                default_active_style: ActiveStyleConfig::Subtle,
                raw_subtitle: Some(if on_opt { "ON" } else { "OFF" }.to_string()),
                default_show_subtitle: true,
                ..Default::default()
            })
        }
        ActionConfig::System { operation, .. } => match operation.trim().to_ascii_lowercase().as_str() {
            "open_settings" => Some(eval_flag(is_settings_focused(ctx))),
            "task_manager" => Some(eval_flag(ctx.exe_name.eq_ignore_ascii_case("Taskmgr.exe"))),
            "browser_back" => (live.browser_can_back == Some(false))
                .then_some(EvaluatedActionState { disabled: true, ..Default::default() }),
            "browser_forward" => (live.browser_can_forward == Some(false))
                .then_some(EvaluatedActionState { disabled: true, ..Default::default() }),
            _ => None,
        },
        ActionConfig::Shortcut { keys } => {
            let disable = (is_shortcut_pair(keys, "alt", "left") && live.browser_can_back == Some(false))
                || (is_shortcut_pair(keys, "alt", "right") && live.browser_can_forward == Some(false));
            disable.then_some(EvaluatedActionState { disabled: true, ..Default::default() })
        }
        ActionConfig::Explorer { .. } => {
            let title = ctx.window_title.trim();
            Some(eval_flag(
                ctx.exe_name.eq_ignore_ascii_case("explorer.exe")
                    && !title.is_empty()
                    && !title.eq_ignore_ascii_case("Program Manager"),
            ))
        }
        ActionConfig::LaunchApp { target, .. } => {
            let (_, target_exe) = validate_launch_target(target).ok()?;
            let active = ctx.exe_name.to_ascii_lowercase();
            let active_stem = active.strip_suffix(".exe").unwrap_or(&active);
            let target_stem = target_exe.strip_suffix(".exe").unwrap_or(&target_exe);
            Some(eval_flag(!active.is_empty() && (active == target_exe || active_stem == target_stem)))
        }
        _ => None,
    }
}

fn display_mode_label(mode: &str) -> Option<&'static str> {
    match mode {
        "internal" => Some("PC Only"),
        "clone" => Some("Duplicate"),
        "extend" => Some("Extend"),
        "external" => Some("Second Only"),
        _ => None,
    }
}

fn is_settings_focused(ctx: &ActiveContext) -> bool {
    if ctx.exe_name.eq_ignore_ascii_case("SystemSettings.exe") {
        return true;
    }
    if ctx.exe_name.eq_ignore_ascii_case("ApplicationFrameHost.exe") {
        let lower = ctx.window_title.to_ascii_lowercase();
        return lower.contains("settings") || lower.contains("configuraci");
    }
    false
}
