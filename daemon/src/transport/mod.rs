pub mod auth;
pub mod http;
mod ws;

use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{DefaultBodyLimit, State};
use axum::middleware;
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use tokio::net::TcpListener;
use tokio::sync::{watch, RwLock};

use crate::actions::ActionRegistry;
use crate::api;
use crate::assets::AssetManager;
use crate::config::{AppConfig, ProfileStore};
use crate::core::models::{
    ActiveContext, ConnectedDevice, GlobalDefaults, HostPowerState, LiveSystemSnapshot,
    OpenWindow, SystemAudioState, TelemetrySnapshot, TelemetryThresholds,
};
use crate::watcher::windows::WindowListProvider;

pub(crate) use auth::is_authorized_bearer;
pub(crate) use http::persist_config;

/// Shared state injected into HTTP and WebSocket handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub profiles: Arc<RwLock<ProfileStore>>,
    pub actions: Arc<ActionRegistry>,
    pub assets: Arc<AssetManager>,
    pub window_provider: Arc<dyn WindowListProvider>,
    pub context_rx: watch::Receiver<ActiveContext>,
    pub audio_tx: watch::Sender<SystemAudioState>,
    pub audio_rx: watch::Receiver<SystemAudioState>,
    pub asset_rev_tx: watch::Sender<u64>,
    pub asset_rev_rx: watch::Receiver<u64>,
    pub profiles_rev_tx: watch::Sender<u64>,
    pub profiles_rev_rx: watch::Receiver<u64>,
    pub windows_tx: watch::Sender<Vec<OpenWindow>>,
    pub windows_rx: watch::Receiver<Vec<OpenWindow>>,
    pub live_state_tx: watch::Sender<LiveSystemSnapshot>,
    pub live_state_rx: watch::Receiver<LiveSystemSnapshot>,
    pub telemetry_rx: watch::Receiver<TelemetrySnapshot>,
    pub power_tx: watch::Sender<HostPowerState>,
    pub power_rx: watch::Receiver<HostPowerState>,
    pub telemetry_thresholds: Arc<RwLock<TelemetryThresholds>>,
    pub global_defaults: Arc<RwLock<GlobalDefaults>>,
    pub config_path: Option<PathBuf>,
    pub studio_dir: Option<PathBuf>,
    pub devices: Arc<RwLock<HashMap<String, ConnectedDevice>>>,
}

/// Watch channels connecting background system monitors to the transport layer.
pub struct StateChannels {
    pub context_rx: watch::Receiver<ActiveContext>,
    pub audio_tx: watch::Sender<SystemAudioState>,
    pub audio_rx: watch::Receiver<SystemAudioState>,
    pub asset_rev_tx: watch::Sender<u64>,
    pub asset_rev_rx: watch::Receiver<u64>,
    pub profiles_rev_tx: watch::Sender<u64>,
    pub profiles_rev_rx: watch::Receiver<u64>,
    pub windows_tx: watch::Sender<Vec<OpenWindow>>,
    pub windows_rx: watch::Receiver<Vec<OpenWindow>>,
    pub live_state_tx: watch::Sender<LiveSystemSnapshot>,
    pub live_state_rx: watch::Receiver<LiveSystemSnapshot>,
    pub telemetry_rx: watch::Receiver<TelemetrySnapshot>,
    pub power_tx: watch::Sender<HostPowerState>,
    pub power_rx: watch::Receiver<HostPowerState>,
}

impl AppState {
    pub fn new(
        config: Arc<AppConfig>,
        profiles: Arc<RwLock<ProfileStore>>,
        actions: Arc<ActionRegistry>,
        assets: Arc<AssetManager>,
        window_provider: Arc<dyn WindowListProvider>,
        channels: StateChannels,
    ) -> Self {
        let telemetry_thresholds = Arc::new(RwLock::new(config.telemetry_thresholds.clone()));
        let global_defaults = Arc::new(RwLock::new(config.global_defaults.clone()));
        Self {
            config,
            profiles,
            actions,
            assets,
            window_provider,
            context_rx: channels.context_rx,
            audio_tx: channels.audio_tx,
            audio_rx: channels.audio_rx,
            asset_rev_tx: channels.asset_rev_tx,
            asset_rev_rx: channels.asset_rev_rx,
            profiles_rev_tx: channels.profiles_rev_tx,
            profiles_rev_rx: channels.profiles_rev_rx,
            windows_tx: channels.windows_tx,
            windows_rx: channels.windows_rx,
            live_state_tx: channels.live_state_tx,
            live_state_rx: channels.live_state_rx,
            telemetry_rx: channels.telemetry_rx,
            power_tx: channels.power_tx,
            power_rx: channels.power_rx,
            telemetry_thresholds,
            global_defaults,
            config_path: None,
            studio_dir: None,
            devices: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn with_config_path(mut self, path: PathBuf) -> Self {
        self.config_path = Some(path);
        self
    }

    pub fn with_studio_dir(mut self, path: Option<PathBuf>) -> Self {
        self.studio_dir = path;
        self
    }
}

/// Builds the Axum router with strict loopback `Host` and `Origin` enforcement.
pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/v1/health", get(http::health_handler))
        .route("/api/v1/audio/outputs", get(http::audio_outputs_handler))
        .route(
            "/api/v1/settings/telemetry",
            get(api::get_telemetry_settings_handler).put(api::put_telemetry_settings_handler),
        )
        .route(
            "/api/v1/settings/global",
            get(api::get_global_settings_handler).put(api::put_global_settings_handler),
        )
        .route("/api/v1/settings/global/apply-theme", axum::routing::post(api::apply_global_theme_handler))
        .route("/api/v1/apps/installed", get(api::list_installed_apps_handler))
        .route("/api/v1/system/pick-file", axum::routing::post(api::pick_file_handler))
        .route("/api/v1/system/pick-folder", axum::routing::post(api::pick_folder_handler))
        .route("/api/v1/profiles", get(api::list_profiles_handler).post(api::create_profile_handler))
        .route(
            "/api/v1/profiles/{id}",
            get(api::get_profile_handler)
                .put(api::upsert_profile_handler)
                .delete(api::delete_profile_handler),
        )
        .route("/api/v1/actions/catalog", get(api::actions_catalog_handler))
        .route("/api/v1/ai-prompt", get(api::get_ai_prompt_handler))
        .route("/api/v1/tablet/connect", axum::routing::post(api::connect_tablet_handler))
        .route("/api/v1/tablet/install-apk", axum::routing::post(api::install_tablet_apk_handler))
        .route("/api/v1/devices", get(api::list_devices_handler))
        .route("/api/v1/processes", get(api::list_processes_handler))
        .route("/api/v1/telemetry", get(api::get_telemetry_handler))
        .route("/api/v1/assets", get(api::list_assets_handler))
        .route(
            "/api/v1/assets/{filename}",
            get(http::asset_download_handler)
                .post(api::upload_asset_handler)
                .layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        )
        .route("/ws", get(ws_upgrade_handler))
        .fallback(get(http::studio_spa_handler))
        .layer(middleware::from_fn(auth::enforce_loopback_host_and_origin))
        .with_state(state)
}

/// Binds strictly to the configured loopback address and serves until `shutdown` resolves.
pub async fn bind_and_serve<F>(
    addr: &str,
    state: Arc<AppState>,
    shutdown: F,
) -> std::io::Result<SocketAddr>
where
    F: Future<Output = ()> + Send + 'static,
{
    let listener = TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;
    axum::serve(listener, build_router(state)).with_graceful_shutdown(shutdown).await?;
    Ok(local_addr)
}

async fn ws_upgrade_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> Response {
    ws.on_upgrade(move |socket| ws::handle_ws_connection(socket, state))
}
