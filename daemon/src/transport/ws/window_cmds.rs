use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::SplitSink;
use tracing::warn;

use crate::actions::audio::execute_audio_action;
use crate::core::protocol::ServerMessage;
use crate::transport::AppState;

use super::handshake::send_json;

pub(super) async fn handle_focus_window(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    hwnd: u64,
) -> bool {
    let provider = Arc::clone(&state.window_provider);
    let ok = match tokio::task::spawn_blocking(move || provider.focus_window(hwnd)).await {
        Ok(Ok(())) => true,
        Ok(Err(err)) => { warn!(device_id = %device_id, hwnd, error = %err, "FocusWindow failed"); false }
        Err(err) => { warn!(device_id = %device_id, hwnd, error = %err, "FocusWindow task panicked"); false }
    };
    send_ack(sender, format!("win_{hwnd}"), ok).await
}

pub(super) async fn handle_close_window(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    hwnd: u64,
) -> bool {
    let provider = Arc::clone(&state.window_provider);
    let state_tx = state.windows_tx.clone();
    let ok = match tokio::task::spawn_blocking(move || {
        let res = provider.close_window(hwnd);
        if res.is_ok() {
            std::thread::sleep(Duration::from_millis(120));
            let next_windows = provider.list_open_windows();
            let _ = state_tx.send(next_windows);
        }
        res
    })
    .await
    {
        Ok(Ok(())) => true,
        Ok(Err(err)) => { warn!(device_id = %device_id, hwnd, error = %err, "CloseWindow failed"); false }
        Err(err) => { warn!(device_id = %device_id, hwnd, error = %err, "CloseWindow task panicked"); false }
    };
    send_ack(sender, format!("close_{hwnd}"), ok).await
}

pub(super) async fn handle_toggle_app_mute(
    sender: &mut SplitSink<WebSocket, Message>,
    state: &AppState,
    device_id: &str,
    exe_name: String,
) -> bool {
    let provider = Arc::clone(&state.window_provider);
    let state_tx = state.windows_tx.clone();
    let exe_clone = exe_name.clone();
    let ok = match tokio::task::spawn_blocking(move || {
        let res = execute_audio_action("process", Some(&exe_clone), "toggle_mute");
        if res.is_ok() {
            let next_windows = provider.list_open_windows();
            let _ = state_tx.send(next_windows);
        }
        res
    })
    .await
    {
        Ok(Ok(_)) => true,
        Ok(Err(err)) => { warn!(device_id = %device_id, exe_name = %exe_name, error = %err, "ToggleAppMute failed"); false }
        Err(err) => { warn!(device_id = %device_id, exe_name = %exe_name, error = %err, "ToggleAppMute task panicked"); false }
    };
    send_ack(sender, format!("mute_{exe_name}"), ok).await
}

async fn send_ack(sender: &mut SplitSink<WebSocket, Message>, item_id: String, ok: bool) -> bool {
    send_json(sender, &ServerMessage::ActionAck { item_id, ok }).await.is_ok()
}
