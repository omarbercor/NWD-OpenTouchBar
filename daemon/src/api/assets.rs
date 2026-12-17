use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::transport::{is_authorized_bearer, AppState};

use super::{bump_asset_rev, unauthorized};

#[derive(Serialize)]
struct AssetUploadResponse {
    filename: String,
}

pub async fn list_assets_handler(headers: HeaderMap, State(state): State<Arc<AppState>>) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let assets = Arc::clone(&state.assets);
    match tokio::task::spawn_blocking(move || assets.list_custom_assets()).await {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Failed listing assets").into_response(),
    }
}

pub async fn upload_asset_handler(
    AxumPath(filename): AxumPath<String>,
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    if body.is_empty() {
        return (StatusCode::BAD_REQUEST, "Empty upload body").into_response();
    }
    let assets = Arc::clone(&state.assets);
    let name_copy = filename.clone();
    let res = tokio::task::spawn_blocking(move || assets.save_custom_asset(&name_copy, &body)).await;
    match res {
        Ok(Ok(saved)) => {
            bump_asset_rev(&state);
            (StatusCode::CREATED, Json(AssetUploadResponse { filename: saved })).into_response()
        }
        Ok(Err(err)) => (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Asset upload task failed").into_response(),
    }
}
