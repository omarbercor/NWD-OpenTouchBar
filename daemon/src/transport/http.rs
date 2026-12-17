use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::assets::is_valid_asset_filename;
use crate::core::protocol::PROTOCOL_VERSION;

use super::{is_authorized_bearer, AppState};

#[derive(Serialize)]
pub(super) struct HealthResponse {
    status: &'static str,
    protocol_version: u32,
    active_exe: String,
    active_profile: String,
    power_state: String,
    connected_devices: usize,
}

#[derive(Deserialize)]
pub(super) struct AssetQuery {
    w: Option<u32>,
    h: Option<u32>,
}

pub(super) async fn health_handler(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let ctx = state.context_rx.borrow().clone();
    let power_state = state.power_rx.borrow().state.clone();
    let count = state.devices.read().await.len();
    Json(HealthResponse {
        status: "ok",
        protocol_version: PROTOCOL_VERSION,
        active_exe: ctx.exe_name,
        active_profile: ctx.profile_id,
        power_state,
        connected_devices: count,
    })
}

pub(super) async fn audio_outputs_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return (StatusCode::UNAUTHORIZED, "Missing or invalid Bearer token").into_response();
    }
    match tokio::task::spawn_blocking(crate::actions::audio_output::list_audio_outputs).await {
        Ok(Ok(outputs)) => (StatusCode::OK, Json(outputs)).into_response(),
        Ok(Err(_)) | Err(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed enumerating audio outputs").into_response()
        }
    }
}

pub(crate) async fn persist_config(state: &AppState) -> Result<(), String> {
    let Some(config_path) = state.config_path.clone() else {
        return Ok(());
    };
    let mut updated_cfg = (*state.config).clone();
    updated_cfg.telemetry_thresholds = state.telemetry_thresholds.read().await.clone();
    updated_cfg.global_defaults = state.global_defaults.read().await.clone();
    match tokio::task::spawn_blocking(move || updated_cfg.save(&config_path)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(err)) => Err(err.to_string()),
        Err(_) => Err("Failed spawning config save task".to_string()),
    }
}

pub(super) async fn asset_download_handler(
    AxumPath(filename): AxumPath<String>,
    Query(query): Query<AssetQuery>,
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return (StatusCode::UNAUTHORIZED, "Missing or invalid Bearer token").into_response();
    }
    if !is_valid_asset_filename(&filename) {
        return (StatusCode::BAD_REQUEST, "Invalid asset filename").into_response();
    }

    let (w, h) = (query.w.unwrap_or(1024), query.h.unwrap_or(600));
    let assets = Arc::clone(&state.assets);
    let name_for_task = filename.clone();
    let res = tokio::task::spawn_blocking(move || assets.get_asset(&name_for_task, w, h)).await;
    match res {
        Ok(Ok(Some(encoded))) => {
            let mut resp = (StatusCode::OK, encoded.bytes).into_response();
            let h = resp.headers_mut();
            h.insert(header::CONTENT_TYPE, HeaderValue::from_static(encoded.content_type));
            h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=3600"));
            if let Ok(hash_val) = HeaderValue::from_str(&encoded.sha256) {
                h.insert("x-asset-sha256", hash_val);
            }
            resp
        }
        Ok(Ok(None)) => (StatusCode::NOT_FOUND, "Asset not found").into_response(),
        Ok(Err(_)) | Err(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed encoding asset").into_response()
        }
    }
}

/// Serves the built React Web Studio SPA and injects the pairing token into `index.html`.
pub async fn studio_spa_handler(uri: Uri, State(state): State<Arc<AppState>>) -> Response {
    let raw_path = uri.path();
    if raw_path.starts_with("/api/") || raw_path == "/ws" {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }
    let Some(studio_dir) = &state.studio_dir else { return studio_not_built_response() };
    let index_path = studio_dir.join("index.html");
    if !index_path.is_file() {
        return studio_not_built_response();
    }

    let rel = raw_path.trim_start_matches('/');
    if !rel.is_empty() && !rel.contains("..") && !rel.contains('\\') {
        if let Some(candidate) = safe_join_canonical(studio_dir, rel).filter(|p| p.is_file()) {
            if candidate == index_path {
                return serve_index_html(&index_path, &state.config.pairing_token).await;
            }
            let mime = content_type_for_path(&candidate);
            if let Ok(Ok(bytes)) = tokio::task::spawn_blocking(move || std::fs::read(&candidate)).await {
                let mut resp = (StatusCode::OK, bytes).into_response();
                resp.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
                resp.headers_mut()
                    .insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
                return resp;
            }
        }
    }

    serve_index_html(&index_path, &state.config.pairing_token).await
}

fn safe_join_canonical(base: &Path, rel: &str) -> Option<PathBuf> {
    let base_canon = std::fs::canonicalize(base).ok()?;
    let candidate = std::fs::canonicalize(base.join(rel)).ok()?;
    candidate.starts_with(&base_canon).then_some(candidate)
}

async fn serve_index_html(index_path: &Path, pairing_token: &str) -> Response {
    let path_owned = index_path.to_path_buf();
    let Ok(Ok(html)) = tokio::task::spawn_blocking(move || std::fs::read_to_string(&path_owned)).await
    else {
        return studio_not_built_response();
    };
    let meta = format!(r#"<meta name="opentouchbar-token" content="{pairing_token}" />"#);
    let injected = if html.contains("</head>") {
        html.replacen("</head>", &format!("  {meta}\n</head>"), 1)
    } else {
        format!("{meta}\n{html}")
    };

    let mut resp = Html(injected).into_response();
    let headers = resp.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    resp
}

fn studio_not_built_response() -> Response {
    let html = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>NWD: OpenTouchBar Studio</title></head>
<body style="font-family:monospace;background:#0e1013;color:#e4e4e7;padding:32px">
<h2>NWD: OpenTouchBar Web Studio is not built yet</h2>
<p>Build the frontend first:</p>
<pre>cd web-studio
npm install
npm run build</pre>
</body></html>"#;
    (StatusCode::SERVICE_UNAVAILABLE, Html(html)).into_response()
}

fn content_type_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("ico") => "image/x-icon",
        Some("json") => "application/json; charset=utf-8",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
