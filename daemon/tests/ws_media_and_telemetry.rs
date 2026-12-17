mod common;

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use phoenixdeck_daemon::core::models::{
    LiveSystemSnapshot, TelemetrySeverity, TelemetrySnapshot, TelemetryThresholds,
};
use phoenixdeck_daemon::core::protocol::ServerMessage;
use phoenixdeck_daemon::transport::build_router;
use tower::ServiceExt;

use common::{authed_request, connect_and_drain_sync, recv_server_msg, setup_state, spawn_test_server};

#[tokio::test]
async fn audio_outputs_endpoint_requires_auth_and_returns_json_array() {
    let h = setup_state();
    let token = h.state.config.pairing_token.clone();
    let app = build_router(h.state);

    let unauth_req = Request::builder()
        .uri("/api/v1/audio/outputs")
        .header(header::HOST, "127.0.0.1:9120")
        .body(Body::empty())
        .expect("unauth audio outputs req");
    let unauth_res = app.clone().oneshot(unauth_req).await.expect("oneshot unauth");
    assert_eq!(unauth_res.status(), StatusCode::UNAUTHORIZED);

    let ok_req = authed_request("GET", "/api/v1/audio/outputs", &token, Body::empty());
    let ok_res = app.oneshot(ok_req).await.expect("oneshot ok");
    assert_eq!(ok_res.status(), StatusCode::OK);
    let body = to_bytes(ok_res.into_body(), 1024 * 1024).await.expect("read outputs body");
    let parsed: serde_json::Value = serde_json::from_slice(&body).expect("json array");
    assert!(parsed.is_array());
}

#[tokio::test]
async fn telemetry_settings_endpoint_validates_and_streams_ws_updates() {
    let h = setup_state();
    let token = h.state.config.pairing_token.clone();
    let app = build_router(Arc::clone(&h.state));

    let unauth_req = Request::builder()
        .uri("/api/v1/settings/telemetry")
        .header(header::HOST, "127.0.0.1:9120")
        .body(Body::empty())
        .expect("unauth telemetry req");
    assert_eq!(
        app.clone().oneshot(unauth_req).await.expect("oneshot unauth").status(),
        StatusCode::UNAUTHORIZED
    );

    let invalid_req = Request::builder()
        .method("PUT")
        .uri("/api/v1/settings/telemetry")
        .header(header::HOST, "127.0.0.1:9120")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"cpu_percent":{"warn":75,"danger":90},"ram_percent":{"warn":80,"danger":92},"gpu_temp_c":{"warn":85,"danger":70},"gpu_percent":{"warn":85,"danger":96}}"#,
        ))
        .expect("invalid telemetry req");
    assert_eq!(
        app.clone().oneshot(invalid_req).await.expect("oneshot invalid").status(),
        StatusCode::BAD_REQUEST
    );

    let put_req = Request::builder()
        .method("PUT")
        .uri("/api/v1/settings/telemetry")
        .header(header::HOST, "127.0.0.1:9120")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"cpu_percent":{"warn":70,"danger":88},"ram_percent":{"warn":75,"danger":90},"gpu_temp_c":{"warn":68,"danger":82},"gpu_percent":{"warn":80,"danger":95}}"#,
        ))
        .expect("put telemetry req");
    assert_eq!(app.clone().oneshot(put_req).await.expect("oneshot put").status(), StatusCode::OK);

    let get_req = authed_request("GET", "/api/v1/settings/telemetry", &token, Body::empty());
    let get_res = app.oneshot(get_req).await.expect("oneshot get");
    assert_eq!(get_res.status(), StatusCode::OK);
    let body = to_bytes(get_res.into_body(), 64 * 1024).await.expect("read settings body");
    let parsed: TelemetryThresholds = serde_json::from_slice(&body).expect("parse thresholds");
    assert_eq!(parsed.gpu_temp_c.warn, 68.0);
    assert_eq!(parsed.gpu_temp_c.danger, 82.0);

    let (addr, shutdown_tx) = spawn_test_server(Arc::clone(&h.state)).await;
    let mut ws = connect_and_drain_sync(addr, &token, "tablet-tel").await;

    let mut metrics = std::collections::BTreeMap::new();
    metrics.insert("cpu_percent".to_string(), 34.0);
    metrics.insert("ram_percent".to_string(), 55.0);
    metrics.insert("gpu_temp_c".to_string(), 82.0);
    let levels = parsed.evaluate_metrics(&metrics);
    h.telemetry_tx.send(TelemetrySnapshot { metrics, levels }).expect("send telemetry");

    match recv_server_msg(&mut ws).await {
        ServerMessage::Telemetry { metrics, levels } => {
            assert_eq!(metrics["gpu_temp_c"], 82.0);
            assert_eq!(levels["gpu_temp_c"], TelemetrySeverity::Danger);
            assert_eq!(levels["cpu_percent"], TelemetrySeverity::Normal);
        }
        other => panic!("Expected TELEMETRY, got {other:?}"),
    }
    let _ = shutdown_tx.send(true);
}

#[tokio::test]
async fn live_media_session_pushes_media_state_over_ws() {
    let h = setup_state();
    let token = h.state.config.pairing_token.clone();
    let (addr, shutdown_tx) = spawn_test_server(Arc::clone(&h.state)).await;
    let mut ws = connect_and_drain_sync(addr, &token, "tablet-media").await;

    h.live_tx
        .send(LiveSystemSnapshot {
            media_playing: Some(true),
            media_title: Some("Age of Empires IV Match".to_string()),
            media_artist: Some("YouTube".to_string()),
            ..Default::default()
        })
        .expect("send live snapshot");

    assert_eq!(
        recv_server_msg(&mut ws).await,
        ServerMessage::MediaState {
            title: Some("Age of Empires IV Match".to_string()),
            artist: Some("YouTube".to_string()),
            playing: true,
        }
    );
    let _ = shutdown_tx.send(true);
}
