use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::SplitSink;

use crate::actions::state::resolve_profile_item_states;
use crate::assets::launch_icons::{collect_all_manifest_assets, enrich_profile_launch_icons};
use crate::core::models::{
    resolve_effective_profile, ActiveContext, ItemState, LiveSystemSnapshot, SystemAudioState,
};
use crate::core::protocol::{ServerMessage, PROTOCOL_VERSION};
use crate::transport::AppState;

use super::handshake::send_json;

pub(super) async fn send_initial_sync(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    screen_w: u32,
    screen_h: u32,
) -> Result<BTreeMap<String, ItemState>, ()> {
    let ack = ServerMessage::HelloAck { protocol_version: PROTOCOL_VERSION, device_id: device_id.to_string() };
    send_json(sender, &ack).await?;
    let manifest = build_manifest_msg(state, screen_w, screen_h).await;
    send_json(sender, &manifest).await?;

    let ctx = state.context_rx.borrow().clone();
    send_switch_profile(sender, ctx).await?;
    let audio = *state.audio_rx.borrow();
    send_system_state(sender, audio).await?;

    let windows = state.windows_rx.borrow().clone();
    send_json(sender, &ServerMessage::OpenWindows { windows }).await?;
    let item_states = compute_current_item_states(state).await;
    send_json(sender, &ServerMessage::ItemStates { states: item_states.clone() }).await?;

    let tel = state.telemetry_rx.borrow().clone();
    if !tel.metrics.is_empty() {
        send_json(sender, &ServerMessage::Telemetry { metrics: tel.metrics, levels: tel.levels }).await?;
    }
    let live = state.live_state_rx.borrow().clone();
    if live.media_title.is_some() {
        let media = ServerMessage::MediaState {
            title: live.media_title,
            artist: live.media_artist,
            playing: live.media_playing.unwrap_or(false),
        };
        send_json(sender, &media).await?;
    }
    let power = state.power_rx.borrow().clone();
    send_json(sender, &ServerMessage::PowerState { state: power.state, idle_mode: power.idle_mode }).await?;
    Ok(item_states)
}

async fn send_switch_profile(sender: &mut SplitSink<WebSocket, Message>, ctx: ActiveContext) -> Result<(), ()> {
    send_json(
        sender,
        &ServerMessage::SwitchProfile {
            profile_id: ctx.profile_id,
            profile_name: ctx.profile_name,
            active_exe: ctx.exe_name,
            window_title: ctx.window_title,
        },
    )
    .await
}

async fn send_system_state(sender: &mut SplitSink<WebSocket, Message>, audio: SystemAudioState) -> Result<(), ()> {
    send_json(
        sender,
        &ServerMessage::SystemState {
            master_volume_pct: audio.master_volume_pct,
            master_muted: audio.master_muted,
            mic_muted: audio.mic_muted,
        },
    )
    .await
}

pub(super) async fn push_context_switch(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    ctx: ActiveContext,
    last_sent_item_states: &mut BTreeMap<String, ItemState>,
) -> Result<(), ()> {
    send_switch_profile(sender, ctx).await?;
    maybe_push_item_states(sender, state, last_sent_item_states).await
}

pub(super) async fn push_audio_state(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    audio: SystemAudioState,
    last_sent_item_states: &mut BTreeMap<String, ItemState>,
) -> Result<(), ()> {
    send_system_state(sender, audio).await?;
    maybe_push_item_states(sender, state, last_sent_item_states).await
}

pub(super) async fn push_live_state(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    live_snapshot: LiveSystemSnapshot,
    last_sent_media: &mut (Option<String>, Option<String>, bool),
    last_sent_item_states: &mut BTreeMap<String, ItemState>,
) -> Result<(), ()> {
    let next_media = (
        live_snapshot.media_title,
        live_snapshot.media_artist,
        live_snapshot.media_playing.unwrap_or(false),
    );
    if next_media != *last_sent_media {
        send_json(
            sender,
            &ServerMessage::MediaState {
                title: next_media.0.clone(),
                artist: next_media.1.clone(),
                playing: next_media.2,
            },
        )
        .await?;
        *last_sent_media = next_media;
    }
    maybe_push_item_states(sender, state, last_sent_item_states).await
}

pub(super) async fn push_profiles_update(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    screen_w: u32,
    screen_h: u32,
    last_sent_item_states: &mut BTreeMap<String, ItemState>,
) -> Result<(), ()> {
    let manifest = build_manifest_msg(state, screen_w, screen_h).await;
    send_json(sender, &manifest).await?;

    let active_profile = resolve_active_profile(state).await;
    send_json(sender, &ServerMessage::ProfileData { profile: Box::new(active_profile) }).await?;
    maybe_push_item_states(sender, state, last_sent_item_states).await
}

async fn resolve_active_profile(state: &AppState) -> crate::core::models::Profile {
    let active_id = state.context_rx.borrow().profile_id.clone();
    let globals = state.global_defaults.read().await.clone();
    let mut profile = {
        let guard = state.profiles.read().await;
        let raw = guard.get(&active_id).unwrap_or_else(|| guard.default_profile());
        resolve_effective_profile(raw, &globals)
    };
    let fallback = profile.clone();
    let assets_mgr = Arc::clone(&state.assets);
    tokio::task::spawn_blocking(move || {
        enrich_profile_launch_icons(&mut profile, &assets_mgr);
        profile
    })
    .await
    .unwrap_or(fallback)
}

async fn compute_current_item_states(state: &AppState) -> BTreeMap<String, ItemState> {
    let ctx = state.context_rx.borrow().clone();
    let audio = *state.audio_rx.borrow();
    let live = state.live_state_rx.borrow().clone();
    let profile = resolve_active_profile(state).await;
    resolve_profile_item_states(&profile, &ctx, audio, &live)
}

pub(super) async fn maybe_push_item_states(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    last_sent: &mut BTreeMap<String, ItemState>,
) -> Result<(), ()> {
    let next = compute_current_item_states(state).await;
    if next != *last_sent {
        send_json(sender, &ServerMessage::ItemStates { states: next.clone() }).await?;
        *last_sent = next;
    }
    Ok(())
}

pub(super) async fn build_manifest_msg(state: &AppState, screen_w: u32, screen_h: u32) -> ServerMessage {
    let assets_mgr = Arc::clone(&state.assets);
    let globals = state.global_defaults.read().await.clone();
    let (profiles, store_clone) = {
        let guard = state.profiles.read().await;
        (guard.manifest_entries_with_globals(&globals), guard.clone())
    };
    let assets = tokio::task::spawn_blocking(move || {
        collect_all_manifest_assets(&store_clone, &globals, &assets_mgr, screen_w, screen_h)
    })
    .await
    .unwrap_or_default();

    ServerMessage::SyncManifest { profiles, assets }
}
