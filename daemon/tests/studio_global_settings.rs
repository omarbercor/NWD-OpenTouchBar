mod common;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use phoenixdeck_daemon::core::models::GlobalDefaults;
use phoenixdeck_daemon::core::protocol::ServerMessage;
use phoenixdeck_daemon::transport::build_router;
use tower::ServiceExt;

use common::{authed_request, connect_and_drain_sync, recv_server_msg, setup_state, spawn_test_server};

#[tokio::test]
async fn global_settings_and_installed_apps_endpoints_work_and_push_ws() {
    let h = setup_state();
    let token = h.state.config.pairing_token.clone();
    let app = build_router(Arc::clone(&h.state));

    let apps_req = authed_request("GET", "/api/v1/apps/installed", &token, Body::empty());
    let apps_res = app.clone().oneshot(apps_req).await.expect("oneshot");
    assert_eq!(apps_res.status(), StatusCode::OK);

    let (addr, shutdown_tx) = spawn_test_server(Arc::clone(&h.state)).await;
    let mut ws = connect_and_drain_sync(addr, &token, "tablet-global").await;

    let mut globals = GlobalDefaults::default();
    globals.default_sidebar.items[0].label = Some("GLOBAL MUTE".to_string());
    let put_global = Request::builder()
        .method("PUT")
        .uri("/api/v1/settings/global")
        .header(header::HOST, "127.0.0.1:9120")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&globals).expect("json")))
        .expect("put global");
    assert_eq!(app.oneshot(put_global).await.expect("oneshot").status(), StatusCode::OK);

    // Wait for ProfileData containing the inherited global sidebar item.
    let mut got_global_sidebar = false;
    for _ in 0..3 {
        let msg = recv_server_msg(&mut ws).await;
        if let ServerMessage::ProfileData { profile } = msg {
            assert_eq!(
                profile.sidebar.as_ref().and_then(|s| s.items[0].label.as_deref()),
                Some("GLOBAL MUTE")
            );
            got_global_sidebar = true;
            break;
        }
    }
    assert!(got_global_sidebar, "expected live ProfileData with updated global sidebar");
    let _ = shutdown_tx.send(true);
}
