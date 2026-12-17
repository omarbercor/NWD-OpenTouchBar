use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::transport::{is_authorized_bearer, AppState};

use super::{catalog, pickers, unauthorized};

#[derive(Serialize)]
pub struct ProcessEntry {
    pub exe_name: String,
    pub window_title: String,
    pub is_active: bool,
}

#[derive(Serialize)]
struct PickFileResponse {
    cancelled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    app: Option<pickers::InstalledApp>,
}

#[derive(Serialize)]
struct PickFolderResponse {
    cancelled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
}

pub async fn actions_catalog_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    (StatusCode::OK, Json(catalog::build_action_catalog())).into_response()
}

pub async fn list_devices_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let mut devices: Vec<_> = state.devices.read().await.values().cloned().collect();
    devices.sort_by(|a, b| a.device_id.cmp(&b.device_id));
    (StatusCode::OK, Json(devices)).into_response()
}

pub async fn list_processes_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let mut map: BTreeMap<String, ProcessEntry> = BTreeMap::new();
    for win in state.windows_rx.borrow().clone() {
        let key = win.exe_name.to_ascii_lowercase();
        let entry = map.entry(key).or_insert_with(|| ProcessEntry {
            exe_name: win.exe_name.clone(),
            window_title: win.title.clone(),
            is_active: win.is_active,
        });
        if win.is_active {
            entry.is_active = true;
            entry.window_title = win.title;
        }
    }
    let ctx = state.context_rx.borrow().clone();
    if !ctx.exe_name.trim().is_empty() {
        let key = ctx.exe_name.to_ascii_lowercase();
        let entry = map.entry(key).or_insert_with(|| ProcessEntry {
            exe_name: ctx.exe_name.clone(),
            window_title: ctx.window_title.clone(),
            is_active: true,
        });
        entry.is_active = true;
    }

    let mut list: Vec<ProcessEntry> = map.into_values().collect();
    list.sort_by(|a, b| {
        b.is_active
            .cmp(&a.is_active)
            .then_with(|| a.exe_name.to_ascii_lowercase().cmp(&b.exe_name.to_ascii_lowercase()))
    });
    (StatusCode::OK, Json(list)).into_response()
}

pub async fn get_telemetry_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let snap = state.telemetry_rx.borrow().clone();
    (StatusCode::OK, Json(snap)).into_response()
}

pub async fn list_installed_apps_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    match tokio::task::spawn_blocking(pickers::list_installed_apps).await {
        Ok(apps) => (StatusCode::OK, Json(apps)).into_response(),
        Err(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed scanning installed apps").into_response()
        }
    }
}

pub async fn pick_file_handler(headers: HeaderMap, State(state): State<Arc<AppState>>) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    match tokio::task::spawn_blocking(pickers::pick_executable_dialog).await {
        Ok(Ok(Some(app))) => {
            (StatusCode::OK, Json(PickFileResponse { cancelled: false, app: Some(app) }))
                .into_response()
        }
        Ok(Ok(None)) => {
            (StatusCode::OK, Json(PickFileResponse { cancelled: true, app: None })).into_response()
        }
        Ok(Err(err)) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "File picker failed").into_response(),
    }
}

pub async fn pick_folder_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    match tokio::task::spawn_blocking(pickers::pick_folder_dialog).await {
        Ok(Ok(Some(path))) => {
            (StatusCode::OK, Json(PickFolderResponse { cancelled: false, path: Some(path) }))
                .into_response()
        }
        Ok(Ok(None)) => {
            (StatusCode::OK, Json(PickFolderResponse { cancelled: true, path: None }))
                .into_response()
        }
        Ok(Err(err)) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Folder picker failed").into_response(),
    }
}

pub async fn get_ai_prompt_handler(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
) -> Response {
    if !is_authorized_bearer(&headers, &state.config.pairing_token) {
        return unauthorized();
    }
    let prompt = std::fs::read_to_string("docs/ai_profilebuilder.md")
        .unwrap_or_else(|_| include_str!("../../../docs/ai_profilebuilder.md").to_string());
    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        prompt,
    )
        .into_response()
}
