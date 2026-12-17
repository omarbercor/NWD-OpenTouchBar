use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use crate::core::models::{GlobalDefaults, TelemetryThresholds};
use crate::transport::{is_authorized_bearer, persist_config, AppState};

use super::{bump_asset_rev, bump_profiles_rev, unauthorized};

#[derive(Deserialize)]
pub struct ApplyGlobalThemeRequest {
    #[serde(default)]
    pub apply_accent: bool,
    #[serde(default = "default_true_flag")]
    pub apply_corner_shape: bool,
    #[serde(default)]
    pub apply_background_mode: bool,
}

const fn default_true_flag() -> bool {
    true
}

pub async fn get_telemetry_settings_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let thresholds = state.telemetry_thresholds.read().await.clone();
    (StatusCode::OK, Json(thresholds)).into_response()
}

pub async fn put_telemetry_settings_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<TelemetryThresholds>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    if !payload.is_valid() {
        return (
            StatusCode::BAD_REQUEST,
            "Invalid telemetry thresholds: warn must be finite, >= 0, and <= danger",
        )
            .into_response();
    }

    *state.telemetry_thresholds.write().await = payload.clone();
    if let Err(err) = persist_config(&state).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, err).into_response();
    }
    (StatusCode::OK, Json(payload)).into_response()
}

pub async fn get_global_settings_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let globals = state.global_defaults.read().await.clone();
    (StatusCode::OK, Json(globals)).into_response()
}

pub async fn put_global_settings_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<GlobalDefaults>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    *state.global_defaults.write().await = payload.clone();
    if let Err(err) = persist_config(&state).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, err).into_response();
    }
    bump_asset_rev(&state);
    bump_profiles_rev(&state);
    (StatusCode::OK, Json(payload)).into_response()
}

pub async fn apply_global_theme_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(req): Json<ApplyGlobalThemeRequest>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let globals = state.global_defaults.read().await.clone();
    let mut store = state.profiles.write().await;
    let profiles = store.list();
    for mut prof in profiles {
        if req.apply_corner_shape {
            prof.theme.corner_shape = globals.corner_shape.clone();
        }
        if req.apply_accent {
            prof.theme.inherit_global_accent = true;
            prof.theme.accent_color = globals.accent_color.clone();
        }
        if req.apply_background_mode {
            prof.theme.background_mode = globals.background_mode;
            prof.theme.background_color = globals.background_color.clone();
            prof.theme.overlay_opacity = globals.overlay_opacity;
        }
        if let Err(err) = store.upsert(prof) {
            return (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response();
        }
    }
    let updated = store.list();
    drop(store);
    bump_profiles_rev(&state);
    (StatusCode::OK, Json(updated)).into_response()
}
