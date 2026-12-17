use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use tracing::warn;

use crate::config::constant_time_eq;
use crate::core::models::ConnectedDevice;
use crate::core::protocol::{ClientMessage, ServerMessage, PROTOCOL_VERSION};
use crate::transport::AppState;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

pub(super) async fn authenticate_client(
    sender: &mut SplitSink<WebSocket, Message>,
    receiver: &mut SplitStream<WebSocket>,
    state: &AppState,
) -> Option<(String, ConnectedDevice)> {
    let hello = match tokio::time::timeout(HANDSHAKE_TIMEOUT, receiver.next()).await {
        Ok(Some(Ok(Message::Text(text)))) => serde_json::from_str::<ClientMessage>(&text).ok(),
        _ => None,
    };

    match hello {
        Some(ClientMessage::Hello {
            protocol_version,
            token,
            device_id,
            device_model,
            android_sdk,
            screen,
        }) => {
            if protocol_version != PROTOCOL_VERSION {
                let _ = send_json(
                    sender,
                    &ServerMessage::Error {
                        code: "UNSUPPORTED_PROTOCOL".to_string(),
                        message: format!("Expected protocol_version {PROTOCOL_VERSION}"),
                    },
                )
                .await;
                return None;
            }
            if !constant_time_eq(token.as_bytes(), state.config.pairing_token.as_bytes()) {
                warn!(device_id = %device_id, "Rejected WebSocket client with invalid pairing token");
                let _ = send_json(
                    sender,
                    &ServerMessage::Error {
                        code: "UNAUTHORIZED".to_string(),
                        message: "Invalid pairing token".to_string(),
                    },
                )
                .await;
                return None;
            }
            let dev = ConnectedDevice {
                device_id: device_id.clone(),
                device_model,
                android_sdk,
                screen,
                battery_pct: None,
                battery_temp_c: None,
                is_charging: None,
            };
            Some((device_id, dev))
        }
        _ => {
            let _ = send_json(
                sender,
                &ServerMessage::Error {
                    code: "INVALID_HANDSHAKE".to_string(),
                    message: "First frame must be HELLO".to_string(),
                },
            )
            .await;
            None
        }
    }
}

pub(super) fn parse_screen_dimensions(screen: &str) -> (u32, u32) {
    let Some((w_str, h_str)) = screen.trim().split_once('x') else {
        return (1024, 600);
    };
    let Ok(w) = w_str.trim().parse::<u32>() else {
        return (1024, 600);
    };
    let Ok(h) = h_str.trim().parse::<u32>() else {
        return (1024, 600);
    };
    (w, h)
}

pub(super) async fn send_json(
    sender: &mut SplitSink<WebSocket, Message>,
    msg: &ServerMessage,
) -> Result<(), ()> {
    let json = serde_json::to_string(msg).map_err(|_| ())?;
    sender.send(Message::Text(json.into())).await.map_err(|_| ())
}
