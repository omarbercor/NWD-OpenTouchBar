pub mod catalog;
pub mod pickers;
pub use pickers as system_pickers;

mod assets;
mod profiles;
mod settings;
mod system;
mod tablet;

use std::sync::Arc;

use axum::http::{StatusCode};
use axum::response::{IntoResponse, Response};

use crate::transport::AppState;

pub use assets::{list_assets_handler, upload_asset_handler};
pub use profiles::{
    create_profile_handler, delete_profile_handler, get_profile_handler, list_profiles_handler,
    upsert_profile_handler,
};
pub use settings::{
    apply_global_theme_handler, get_global_settings_handler, get_telemetry_settings_handler,
    put_global_settings_handler, put_telemetry_settings_handler, ApplyGlobalThemeRequest,
};
pub use system::{
    actions_catalog_handler, get_ai_prompt_handler, get_telemetry_handler, list_devices_handler,
    list_installed_apps_handler, list_processes_handler, pick_file_handler, pick_folder_handler,
    ProcessEntry,
};
pub use tablet::{connect_tablet_handler, install_tablet_apk_handler};
pub use crate::transport::http::studio_spa_handler;

pub(super) fn unauthorized() -> Response {
    (StatusCode::UNAUTHORIZED, "Missing or invalid Bearer token").into_response()
}

pub(super) fn bump_profiles_rev(state: &Arc<AppState>) {
    let next = state.profiles_rev_rx.borrow().wrapping_add(1);
    let _ = state.profiles_rev_tx.send(next);
}

pub(super) fn bump_asset_rev(state: &Arc<AppState>) {
    let next = state.asset_rev_rx.borrow().wrapping_add(1);
    let _ = state.asset_rev_tx.send(next);
}
