mod common;

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use image::RgbImage;
use phoenixdeck_daemon::core::models::Profile;
use phoenixdeck_daemon::core::protocol::ServerMessage;
use phoenixdeck_daemon::transport::build_router;
use tower::ServiceExt;

use common::{authed_request, connect_and_drain_sync, recv_server_msg, setup_state, spawn_test_server};

#[tokio::test]
async fn asset_endpoint_authenticates_and_streams_jpeg() {
    let h = setup_state();
    let token = h.state.config.pairing_token.clone();
    let app = build_router(h.state);

    let unauth_req = Request::builder()
        .uri("/api/v1/assets/desktop_wallpaper.jpg")
        .header(header::HOST, "127.0.0.1:9120")
        .body(Body::empty())
        .expect("unauth req");
    assert_eq!(
        app.clone().oneshot(unauth_req).await.expect("oneshot unauth").status(),
        StatusCode::UNAUTHORIZED
    );

    let bad_req = authed_request("GET", "/api/v1/assets/..evil.jpg", &token, Body::empty());
    assert_eq!(
        app.clone().oneshot(bad_req).await.expect("oneshot bad name").status(),
        StatusCode::BAD_REQUEST
    );

    let ok_req = authed_request(
        "GET",
        "/api/v1/assets/desktop_wallpaper.jpg?w=640&h=360",
        &token,
        Body::empty(),
    );
    let ok_res = app.oneshot(ok_req).await.expect("oneshot ok");
    assert_eq!(ok_res.status(), StatusCode::OK);
    assert_eq!(
        ok_res.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some("image/jpeg")
    );
    let sha_hdr = ok_res
        .headers()
        .get("x-asset-sha256")
        .and_then(|v| v.to_str().ok())
        .expect("sha header");
    assert_eq!(sha_hdr.len(), 64);

    let body = to_bytes(ok_res.into_body(), 1024 * 1024).await.expect("read body");
    assert!(body.starts_with(&[0xFF, 0xD8]));
}

#[tokio::test]
async fn studio_api_profile_crud_catalog_assets_and_origin_guard() {
    let h = setup_state();
    let token = h.state.config.pairing_token.clone();
    let app = build_router(Arc::clone(&h.state));

    // Rejects non-loopback Origin header (CSRF/DNS rebinding mitigation).
    let evil_origin_req = Request::builder()
        .uri("/api/v1/profiles")
        .header(header::HOST, "127.0.0.1:9120")
        .header(header::ORIGIN, "https://evil.example.com")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .expect("evil origin req");
    assert_eq!(
        app.clone().oneshot(evil_origin_req).await.expect("oneshot").status(),
        StatusCode::FORBIDDEN
    );

    for uri in [
        "/api/v1/actions/catalog",
        "/api/v1/devices",
        "/api/v1/processes",
        "/api/v1/telemetry",
    ] {
        let req = authed_request("GET", uri, &token, Body::empty());
        assert_eq!(
            app.clone().oneshot(req).await.expect("oneshot").status(),
            StatusCode::OK,
            "failed endpoint {uri}"
        );
    }

    let mut created_prof: Profile = h.state.profiles.read().await.default_profile().clone();
    created_prof.id = "blender".to_string();
    created_prof.name = "Blender".to_string();
    created_prof.target_exe = Some("blender.exe".to_string());

    let create_req = json_req("POST", "/api/v1/profiles", &token, &created_prof);
    assert_eq!(app.clone().oneshot(create_req).await.expect("oneshot create").status(), StatusCode::CREATED);

    created_prof.name = "Blender 4.x".to_string();
    let put_req = json_req("PUT", "/api/v1/profiles/blender", &token, &created_prof);
    assert_eq!(app.clone().oneshot(put_req).await.expect("oneshot put").status(), StatusCode::OK);

    let del_default = authed_request("DELETE", "/api/v1/profiles/default", &token, Body::empty());
    assert_eq!(app.clone().oneshot(del_default).await.expect("oneshot").status(), StatusCode::BAD_REQUEST);

    let del_custom = authed_request("DELETE", "/api/v1/profiles/blender", &token, Body::empty());
    assert_eq!(app.clone().oneshot(del_custom).await.expect("oneshot").status(), StatusCode::NO_CONTENT);

    let mut png_bytes = Vec::new();
    let img = RgbImage::from_fn(24, 24, |_, _| image::Rgb([10, 20, 30]));
    img.write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
        .expect("encode png");
    let upload_req = authed_request("POST", "/api/v1/assets/studio_bg.png", &token, Body::from(png_bytes));
    assert_eq!(app.clone().oneshot(upload_req).await.expect("oneshot upload").status(), StatusCode::CREATED);

    let list_assets_req = authed_request("GET", "/api/v1/assets", &token, Body::empty());
    let list_assets_res = app.clone().oneshot(list_assets_req).await.expect("oneshot");
    assert_eq!(list_assets_res.status(), StatusCode::OK);
    let assets_body = to_bytes(list_assets_res.into_body(), 1024 * 64).await.expect("read assets");
    let asset_names: Vec<String> = serde_json::from_slice(&assets_body).expect("parse assets");
    assert!(asset_names.contains(&"studio_bg.png".to_string()));

    let (addr, shutdown_tx) = spawn_test_server(Arc::clone(&h.state)).await;
    let mut ws = connect_and_drain_sync(addr, &token, "tablet-live").await;

    let mut default_prof = h.state.profiles.read().await.default_profile().clone();
    default_prof.name = "Updated Controls".to_string();
    let live_put = json_req("PUT", "/api/v1/profiles/default", &token, &default_prof);
    assert_eq!(app.oneshot(live_put).await.expect("oneshot").status(), StatusCode::OK);

    assert!(matches!(recv_server_msg(&mut ws).await, ServerMessage::SyncManifest { .. }));
    assert!(matches!(
        recv_server_msg(&mut ws).await,
        ServerMessage::ProfileData { ref profile } if profile.name == "Updated Controls"
    ));
    let _ = shutdown_tx.send(true);
}

fn json_req(method: &str, uri: &str, token: &str, payload: &Profile) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, "127.0.0.1:9120")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(payload).expect("json")))
        .expect("build json req")
}
