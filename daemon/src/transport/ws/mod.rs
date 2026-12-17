mod handshake;
mod inbound;
mod input_cmds;
mod sync;
mod window_cmds;

use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use tracing::{info, warn};

use crate::core::protocol::ServerMessage;

use super::AppState;
use handshake::{authenticate_client, parse_screen_dimensions, send_json};

pub(super) async fn handle_ws_connection(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    let Some((device_id, device)) = authenticate_client(&mut sender, &mut receiver, &state).await else {
        return;
    };

    info!(
        device_id = %device_id,
        model = %device.device_model,
        screen = %device.screen,
        "Tablet authenticated"
    );
    let (screen_w, screen_h) = parse_screen_dimensions(&device.screen);
    state.devices.write().await.insert(device_id.clone(), device);

    let Ok(mut last_sent_item_states) =
        sync::send_initial_sync(&mut sender, &state, &device_id, screen_w, screen_h).await
    else {
        state.devices.write().await.remove(&device_id);
        return;
    };

    let mut context_rx = state.context_rx.clone();
    let mut audio_rx = state.audio_rx.clone();
    let mut asset_rev_rx = state.asset_rev_rx.clone();
    let mut windows_rx = state.windows_rx.clone();
    let mut live_state_rx = state.live_state_rx.clone();
    let mut telemetry_rx = state.telemetry_rx.clone();
    let mut profiles_rev_rx = state.profiles_rev_rx.clone();
    let mut power_rx = state.power_rx.clone();
    context_rx.mark_unchanged();
    audio_rx.mark_unchanged();
    asset_rev_rx.mark_unchanged();
    windows_rx.mark_unchanged();
    live_state_rx.mark_unchanged();
    telemetry_rx.mark_unchanged();
    profiles_rev_rx.mark_unchanged();
    power_rx.mark_unchanged();

    let initial_live = state.live_state_rx.borrow().clone();
    let mut last_sent_media = (
        initial_live.media_title,
        initial_live.media_artist,
        initial_live.media_playing.unwrap_or(false),
    );
    let mut ping_ticker = tokio::time::interval_at(
        tokio::time::Instant::now() + std::time::Duration::from_secs(4),
        std::time::Duration::from_secs(4),
    );
    ping_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            changed = context_rx.changed() => {
                if changed.is_err() { break; }
                let ctx = context_rx.borrow().clone();
                if sync::push_context_switch(&mut sender, &state, ctx, &mut last_sent_item_states).await.is_err() {
                    break;
                }
            }
            audio_changed = audio_rx.changed() => {
                if audio_changed.is_err() { break; }
                let audio = *audio_rx.borrow();
                if sync::push_audio_state(&mut sender, &state, audio, &mut last_sent_item_states).await.is_err() {
                    break;
                }
            }
            live_changed = live_state_rx.changed() => {
                if live_changed.is_err() { break; }
                let live_snapshot = live_state_rx.borrow().clone();
                if sync::push_live_state(&mut sender, &state, live_snapshot, &mut last_sent_media, &mut last_sent_item_states).await.is_err() {
                    break;
                }
            }
            asset_changed = asset_rev_rx.changed() => {
                if asset_changed.is_err() { break; }
                let manifest = sync::build_manifest_msg(&state, screen_w, screen_h).await;
                if send_json(&mut sender, &manifest).await.is_err() { break; }
            }
            profiles_changed = profiles_rev_rx.changed() => {
                if profiles_changed.is_err() { break; }
                if sync::push_profiles_update(&mut sender, &state, screen_w, screen_h, &mut last_sent_item_states).await.is_err() {
                    break;
                }
            }
            windows_changed = windows_rx.changed() => {
                if windows_changed.is_err() { break; }
                let windows = windows_rx.borrow().clone();
                if send_json(&mut sender, &ServerMessage::OpenWindows { windows }).await.is_err() { break; }
            }
            telemetry_changed = telemetry_rx.changed() => {
                if telemetry_changed.is_err() { break; }
                let snap = telemetry_rx.borrow().clone();
                if !snap.metrics.is_empty() {
                    let msg = ServerMessage::Telemetry { metrics: snap.metrics, levels: snap.levels };
                    if send_json(&mut sender, &msg).await.is_err() { break; }
                }
            }
            power_changed = power_rx.changed() => {
                if power_changed.is_err() { break; }
                let power = power_rx.borrow().clone();
                let msg = ServerMessage::PowerState { state: power.state, idle_mode: power.idle_mode };
                if send_json(&mut sender, &msg).await.is_err() { break; }
            }
            _ = ping_ticker.tick() => {
                if sender.send(Message::Ping(Vec::new().into())).await.is_err() { break; }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if !inbound::handle_client_frame(&mut sender, &state, &device_id, &text).await {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(err)) => {
                        warn!(device_id = %device_id, error = %err, "WebSocket read error");
                        break;
                    }
                }
            }
        }
    }

    state.devices.write().await.remove(&device_id);
    info!(device_id = %device_id, "Tablet disconnected");
}
