mod common;

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use futures_util::{SinkExt, StreamExt};
use phoenixdeck_daemon::assets::DESKTOP_WALLPAPER_ASSET;
use phoenixdeck_daemon::config::ProfileStore;
use phoenixdeck_daemon::core::models::{ActiveContext, HostPowerState};
use phoenixdeck_daemon::core::protocol::{ClientMessage, ServerMessage, PROTOCOL_VERSION};
use phoenixdeck_daemon::transport::build_router;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tower::ServiceExt;

use common::{recv_server_msg, setup_state, spawn_test_server};

#[tokio::test]
async fn rejects_invalid_pairing_token() {
    let h = setup_state();
    let (addr, shutdown_tx) = spawn_test_server(h.state).await;

    let url = format!("ws://{addr}/ws");
    let (mut ws, _) = connect_async(&url).await.expect("connect ws");

    let bad_hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        token: "wrong_token".to_string(),
        device_id: "tablet-1".to_string(),
        device_model: "Lenovo TB-7504X".to_string(),
        android_sdk: 24,
        screen: "1024x600".to_string(),
    };
    ws.send(WsMessage::Text(serde_json::to_string(&bad_hello).expect("serialize").into()))
        .await
        .expect("send bad hello");

    let reply = recv_server_msg(&mut ws).await;
    assert!(matches!(reply, ServerMessage::Error { ref code, .. } if code == "UNAUTHORIZED"));

    while let Some(Ok(msg)) = ws.next().await {
        if matches!(msg, WsMessage::Close(_)) {
            break;
        }
    }
    let _ = shutdown_tx.send(true);
}

#[tokio::test]
async fn handshake_sync_action_and_live_profile_switch() {
    let h = setup_state();
    let valid_token = h.state.config.pairing_token.clone();
    let (addr, shutdown_tx) = spawn_test_server(h.state).await;

    let url = format!("ws://{addr}/ws");
    let (mut ws, _) = connect_async(&url).await.expect("connect ws");

    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        token: valid_token,
        device_id: "lenovo-tb-7504x".to_string(),
        device_model: "Lenovo TB-7504X".to_string(),
        android_sdk: 24,
        screen: "1024x600".to_string(),
    };
    ws.send(WsMessage::Text(serde_json::to_string(&hello).expect("serialize").into()))
        .await
        .expect("send hello");

    assert_eq!(
        recv_server_msg(&mut ws).await,
        ServerMessage::HelloAck {
            protocol_version: PROTOCOL_VERSION,
            device_id: "lenovo-tb-7504x".to_string(),
        }
    );

    match recv_server_msg(&mut ws).await {
        ServerMessage::SyncManifest { profiles, assets } => {
            assert_eq!(profiles.len(), 2);
            assert_eq!(assets.len(), 1);
            assert_eq!(assets[0].filename, DESKTOP_WALLPAPER_ASSET);
            assert_eq!(assets[0].hash.len(), 64);
        }
        other => panic!("Expected SYNC_MANIFEST, got {other:?}"),
    }

    assert!(matches!(
        recv_server_msg(&mut ws).await,
        ServerMessage::SwitchProfile { ref profile_id, .. } if profile_id == "default"
    ));
    assert!(matches!(recv_server_msg(&mut ws).await, ServerMessage::SystemState { .. }));
    assert!(matches!(
        recv_server_msg(&mut ws).await,
        ServerMessage::OpenWindows { ref windows } if windows.len() == 1 && windows[0].hwnd == 42
    ));
    assert!(matches!(recv_server_msg(&mut ws).await, ServerMessage::ItemStates { .. }));
    assert!(matches!(
        recv_server_msg(&mut ws).await,
        ServerMessage::PowerState { ref state, .. } if state == "active"
    ));

    let trigger = ClientMessage::TriggerAction {
        profile_id: "default".to_string(),
        item_id: "btn_copy".to_string(),
        event: Default::default(),
    };
    ws.send(WsMessage::Text(serde_json::to_string(&trigger).expect("serialize").into()))
        .await
        .expect("send trigger");
    assert_eq!(
        recv_server_msg(&mut ws).await,
        ServerMessage::ActionAck { item_id: "btn_copy".to_string(), ok: true }
    );
    assert_eq!(h.shortcut_calls.load(Ordering::SeqCst), 1);

    let focus_msg = ClientMessage::FocusWindow { hwnd: 42 };
    ws.send(WsMessage::Text(serde_json::to_string(&focus_msg).expect("serialize").into()))
        .await
        .expect("send focus_window");
    assert_eq!(
        recv_server_msg(&mut ws).await,
        ServerMessage::ActionAck { item_id: "win_42".to_string(), ok: true }
    );
    assert_eq!(h.last_focused_hwnd.load(Ordering::SeqCst), 42);

    h.ctx_tx
        .send(ActiveContext {
            exe_name: "Code.exe".to_string(),
            window_title: "main.rs - PhoenixDeck".to_string(),
            profile_id: "vscode".to_string(),
            profile_name: "VS Code".to_string(),
        })
        .expect("send active context");

    assert_eq!(
        recv_server_msg(&mut ws).await,
        ServerMessage::SwitchProfile {
            profile_id: "vscode".to_string(),
            profile_name: "VS Code".to_string(),
            active_exe: "Code.exe".to_string(),
            window_title: "main.rs - PhoenixDeck".to_string(),
        }
    );
    h.power_tx.send(HostPowerState::locked()).expect("send power lock");
    assert_eq!(
        recv_server_msg(&mut ws).await,
        ServerMessage::PowerState {
            state: "locked".to_string(),
            idle_mode: Some("wallpaper_lock".to_string()),
        }
    );
    let _ = shutdown_tx.send(true);
}

#[tokio::test]
async fn health_endpoint_enforces_loopback_host() {
    let h = setup_state();
    let app = build_router(h.state);

    let ok_req = Request::builder()
        .uri("/api/v1/health")
        .header(header::HOST, "127.0.0.1:9120")
        .body(Body::empty())
        .expect("build ok request");
    assert_eq!(app.clone().oneshot(ok_req).await.expect("oneshot ok").status(), StatusCode::OK);

    let bad_req = Request::builder()
        .uri("/api/v1/health")
        .header(header::HOST, "evil.com")
        .body(Body::empty())
        .expect("build bad request");
    assert_eq!(app.oneshot(bad_req).await.expect("oneshot bad").status(), StatusCode::FORBIDDEN);
}

#[test]
fn starter_repo_profiles_parse_cleanly() {
    let repo_profiles = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("profiles");
    let store = ProfileStore::load_from_dir(&repo_profiles).expect("load repo profiles");
    let default_prof = store.get("default").expect("default profile");
    assert!(default_prof.sidebar.as_ref().is_some_and(|s| s.visible && !s.items.is_empty()));
    assert!(store.get("browser").is_some());
    assert!(store.get("vscode").is_some());
    assert!(store.get("aoe4").is_some());
}
