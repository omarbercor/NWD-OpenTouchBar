use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::tablet::{connect_usb_tablet, install_tablet_apk};
use crate::transport::{is_authorized_bearer, AppState};

use super::unauthorized;

pub async fn connect_tablet_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let addr = state.config.bind_addr.clone();
    let token = state.config.pairing_token.clone();
    match tokio::task::spawn_blocking(move || connect_usb_tablet(&addr, &token)).await {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn install_tablet_apk_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let addr = state.config.bind_addr.clone();
    let token = state.config.pairing_token.clone();
    match tokio::task::spawn_blocking(move || install_tablet_apk(&addr, &token)).await {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
