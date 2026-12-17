use std::sync::Arc;

use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::config::ConfigError;
use crate::core::models::Profile;
use crate::transport::{is_authorized_bearer, AppState};

use super::{bump_profiles_rev, unauthorized};

pub async fn list_profiles_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let list = state.profiles.read().await.list();
    (StatusCode::OK, Json(list)).into_response()
}

pub async fn get_profile_handler(
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let store = state.profiles.read().await;
    match store.get(&id) {
        Some(profile) => (StatusCode::OK, Json(profile.clone())).into_response(),
        None => (StatusCode::NOT_FOUND, "Profile not found").into_response(),
    }
}

pub async fn create_profile_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(profile): Json<Profile>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let mut store = state.profiles.write().await;
    if store.get(&profile.id).is_some() {
        return (StatusCode::CONFLICT, format!("Profile '{}' already exists", profile.id))
            .into_response();
    }
    match store.upsert(profile.clone()) {
        Ok(_) => {
            drop(store);
            bump_profiles_rev(&state);
            (StatusCode::CREATED, Json(profile)).into_response()
        }
        Err(ConfigError::InvalidProfileId(msg)) | Err(ConfigError::InvalidGrid(msg)) => {
            (StatusCode::BAD_REQUEST, msg).into_response()
        }
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

pub async fn upsert_profile_handler(
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(profile): Json<Profile>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    if profile.id != id {
        return (StatusCode::BAD_REQUEST, "Profile body 'id' must match URL path id")
            .into_response();
    }
    let mut store = state.profiles.write().await;
    match store.upsert(profile.clone()) {
        Ok(_) => {
            drop(store);
            bump_profiles_rev(&state);
            (StatusCode::OK, Json(profile)).into_response()
        }
        Err(ConfigError::InvalidProfileId(msg)) | Err(ConfigError::InvalidGrid(msg)) => {
            (StatusCode::BAD_REQUEST, msg).into_response()
        }
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

pub async fn delete_profile_handler(
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let mut store = state.profiles.write().await;
    match store.delete(&id) {
        Ok(true) => {
            drop(store);
            bump_profiles_rev(&state);
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(false) => (StatusCode::NOT_FOUND, "Profile not found").into_response(),
        Err(ConfigError::CannotDeleteDefault) => {
            (StatusCode::BAD_REQUEST, "Cannot delete 'default' profile").into_response()
        }
        Err(ConfigError::InvalidProfileId(msg)) => (StatusCode::BAD_REQUEST, msg).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}
