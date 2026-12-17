use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::SplitSink;
use tracing::warn;

use crate::actions::audio::read_system_audio_state;
use crate::actions::state::read_live_snapshot;
use crate::assets::favicons::{favicon_asset_for_url, fetch_favicon_png};
use crate::assets::launch_icons::enrich_profile_launch_icons;
use crate::core::models::{resolve_effective_profile, ActionConfig, DeckItem, HostPowerState};
use crate::core::protocol::{ClientMessage, ServerMessage};
use crate::transport::AppState;

use super::handshake::send_json;
use super::input_cmds::{
    handle_key_input, handle_mouse_button, handle_mouse_move, handle_mouse_scroll,
    handle_text_input,
};
use super::window_cmds::{handle_close_window, handle_focus_window, handle_toggle_app_mute};

const BATTERY_WARN_TEMP_C: f32 = 42.0;

pub(super) async fn handle_client_frame(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    raw: &str,
) -> bool {
    let Ok(msg) = serde_json::from_str::<ClientMessage>(raw) else {
        let err = ServerMessage::Error {
            code: "BAD_MESSAGE".to_string(),
            message: "Malformed client message".to_string(),
        };
        let _ = send_json(sender, &err).await;
        return true;
    };

    match msg {
        ClientMessage::RequestProfile { profile_id } => {
            let globals = state.global_defaults.read().await.clone();
            let found = state
                .profiles
                .read()
                .await
                .get(&profile_id)
                .map(|p| resolve_effective_profile(p, &globals));
            let reply = match found {
                Some(mut profile) => {
                    let assets_mgr = Arc::clone(&state.assets);
                    let fallback = profile.clone();
                    let enriched = tokio::task::spawn_blocking(move || {
                        enrich_profile_launch_icons(&mut profile, &assets_mgr);
                        profile
                    })
                    .await
                    .unwrap_or(fallback);
                    ServerMessage::ProfileData { profile: Box::new(enriched) }
                }
                None => ServerMessage::Error {
                    code: "NOT_FOUND".to_string(),
                    message: format!("Unknown profile_id '{profile_id}'"),
                },
            };
            send_json(sender, &reply).await.is_ok()
        }
        ClientMessage::TriggerAction { profile_id, item_id, .. } => {
            handle_trigger_action(sender, state, device_id, &profile_id, item_id).await
        }
        ClientMessage::SetValue { profile_id, item_id, value } => {
            handle_set_value(sender, state, device_id, &profile_id, item_id, value).await
        }
        ClientMessage::FocusWindow { hwnd } => handle_focus_window(sender, state, device_id, hwnd).await,
        ClientMessage::CloseWindow { hwnd } => handle_close_window(sender, state, device_id, hwnd).await,
        ClientMessage::ToggleAppMute { exe_name } => handle_toggle_app_mute(sender, state, device_id, exe_name).await,
        ClientMessage::MouseMove { dx, dy } => handle_mouse_move(device_id, dx, dy),
        ClientMessage::MouseButton { button, event } => handle_mouse_button(device_id, &button, event),
        ClientMessage::MouseScroll { dx, dy } => handle_mouse_scroll(device_id, dx, dy),
        ClientMessage::TextInput { text } => handle_text_input(device_id, &text),
        ClientMessage::KeyInput { key, modifiers } => handle_key_input(device_id, &key, &modifiers),
        ClientMessage::DeviceStatus { battery_pct, battery_temp_c, is_charging } => {
            if battery_temp_c >= BATTERY_WARN_TEMP_C {
                warn!(device_id = %device_id, battery_temp_c, battery_pct, "Tablet battery temperature threshold exceeded");
            }
            if let Some(dev) = state.devices.write().await.get_mut(device_id) {
                dev.battery_pct = Some(battery_pct);
                dev.battery_temp_c = Some(battery_temp_c);
                dev.is_charging = Some(is_charging);
            }
            true
        }
        ClientMessage::Hello { .. } => true,
    }
}

async fn handle_trigger_action(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    profile_id: &str,
    item_id: String,
) -> bool {
    let Some(item) = find_item(state, profile_id, &item_id).await else {
        warn!(device_id = %device_id, profile_id, item_id = %item_id, "Unknown action item");
        return send_ack(sender, item_id, false).await;
    };

    let is_browser_nav = is_browser_nav_action(item.action.as_ref());
    let open_url = match &item.action {
        Some(ActionConfig::OpenUrl { url }) => Some(url.clone()),
        _ => None,
    };
    let should_refresh_audio = matches!(
        item.action,
        Some(ActionConfig::Audio { .. } | ActionConfig::AudioOutput { .. } | ActionConfig::Media { .. })
    );
    let should_refresh_live = is_browser_nav
        || matches!(
            item.action,
            Some(ActionConfig::AudioOutput { .. } | ActionConfig::Media { .. } | ActionConfig::Display { .. } | ActionConfig::Radio { .. })
        );
    let settle_ms = match item.action {
        Some(ActionConfig::Display { .. }) => 450,
        _ if is_browser_nav => 250,
        Some(ActionConfig::Media { .. }) => 80,
        _ => 0,
    };
    let include_radios = matches!(item.action, Some(ActionConfig::Radio { .. }));
    let nav_exe = is_browser_nav.then(|| state.context_rx.borrow().exe_name.clone());
    let transition_state = match &item.action {
        Some(ActionConfig::Power { operation }) => power_transition_for_op(operation),
        _ => None,
    };
    if let Some(ref ps) = transition_state {
        let _ = state.power_tx.send(ps.clone());
        let msg = ServerMessage::PowerState {
            state: ps.state.clone(),
            idle_mode: ps.idle_mode.clone(),
        };
        let _ = send_json(sender, &msg).await;
        tokio::time::sleep(Duration::from_millis(180)).await;
    }

    let actions = Arc::clone(&state.actions);
    let exec_res = tokio::task::spawn_blocking(move || {
        let res = actions.execute_item(&item);
        let next_audio = (res.is_ok() && should_refresh_audio).then(read_system_audio_state);
        let next_live = (res.is_ok() && should_refresh_live).then(|| {
            if settle_ms > 0 {
                std::thread::sleep(Duration::from_millis(settle_ms));
            }
            read_live_snapshot(include_radios, nav_exe.as_deref())
        });
        (res, next_audio, next_live)
    })
    .await;

    let ok = match exec_res {
        Ok((Ok(()), next_audio, next_live)) => {
            if let Some(audio) = next_audio { let _ = state.audio_tx.send(audio); }
            if let Some(live) = next_live { let _ = state.live_state_tx.send(live); }
            if let Some(url) = open_url { spawn_first_visit_favicon(state, url); }
            true
        }
        Ok((Err(err), _, _)) => {
            if transition_state.is_some() {
                let _ = state.power_tx.send(HostPowerState::active());
            }
            warn!(device_id = %device_id, item_id = %item_id, error = %err, "Action failed");
            false
        }
        Err(err) => {
            if transition_state.is_some() {
                let _ = state.power_tx.send(HostPowerState::active());
            }
            warn!(device_id = %device_id, item_id = %item_id, error = %err, "Action task panicked");
            false
        }
    };
    send_ack(sender, item_id, ok).await
}

async fn handle_set_value(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    profile_id: &str,
    item_id: String,
    value: f32,
) -> bool {
    let Some(control) = find_item(state, profile_id, &item_id).await.and_then(|item| item.control) else {
        return send_ack(sender, item_id, false).await;
    };
    let actions = Arc::clone(&state.actions);
    let exec_res = tokio::task::spawn_blocking(move || actions.set_control_value(&control, value)).await;
    let ok = match exec_res {
        Ok(Ok(Some(next_audio))) => { let _ = state.audio_tx.send(next_audio); true }
        Ok(Ok(None)) => true,
        Ok(Err(err)) => { warn!(device_id = %device_id, item_id = %item_id, error = %err, "Slider update failed"); false }
        Err(err) => { warn!(device_id = %device_id, item_id = %item_id, error = %err, "Slider task panicked"); false }
    };
    send_ack(sender, item_id, ok).await
}

fn is_browser_nav_action(action: Option<&ActionConfig>) -> bool {
    match action {
        Some(ActionConfig::System { operation, .. }) => {
            matches!(operation.trim().to_ascii_lowercase().as_str(), "browser_back" | "browser_forward")
        }
        Some(ActionConfig::Shortcut { keys }) => {
            keys.len() == 2
                && keys[0].eq_ignore_ascii_case("alt")
                && (keys[1].eq_ignore_ascii_case("left") || keys[1].eq_ignore_ascii_case("right"))
        }
        _ => false,
    }
}

fn spawn_first_visit_favicon(state: &AppState, url: String) {
    let Some((host, filename)) = favicon_asset_for_url(&url) else { return };
    if state.assets.get_cached_icon_entry(&filename).is_some() {
        return;
    }
    let assets = Arc::clone(&state.assets);
    let asset_rev_tx = state.asset_rev_tx.clone();
    let profiles_rev_tx = state.profiles_rev_tx.clone();
    tokio::spawn(async move {
        let saved = tokio::task::spawn_blocking(move || {
            let png = fetch_favicon_png(&host)?;
            assets.save_icon_png(&filename, png)
        })
        .await;
        if let Ok(Some(_)) = saved {
            let next_a = asset_rev_tx.borrow().wrapping_add(1);
            let next_p = profiles_rev_tx.borrow().wrapping_add(1);
            let _ = asset_rev_tx.send(next_a);
            let _ = profiles_rev_tx.send(next_p);
        }
    });
}

fn power_transition_for_op(op: &str) -> Option<HostPowerState> {
    match op.trim().to_ascii_lowercase().as_str() {
        "sleep" => Some(HostPowerState::suspending()),
        "hibernate" => Some(HostPowerState::hibernating()),
        "restart" => Some(HostPowerState::restarting()),
        "shutdown" => Some(HostPowerState::shutting_down()),
        _ => None,
    }
}

async fn send_ack(sender: &mut SplitSink<WebSocket, Message>, item_id: String, ok: bool) -> bool {
    send_json(sender, &ServerMessage::ActionAck { item_id, ok }).await.is_ok()
}

async fn find_item(state: &AppState, profile_id: &str, item_id: &str) -> Option<DeckItem> {
    let globals = state.global_defaults.read().await.clone();
    let profile = {
        let guard = state.profiles.read().await;
        resolve_effective_profile(guard.get(profile_id)?, &globals)
    };
    profile
        .items
        .iter()
        .chain(profile.sidebar.iter().flat_map(|s| s.items.iter()))
        .find(|item| item.id == item_id)
        .cloned()
}
