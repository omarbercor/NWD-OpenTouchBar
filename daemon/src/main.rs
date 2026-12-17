#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod paths;
mod runtime;
mod tray;

use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use phoenixdeck_daemon::actions::audio::read_system_audio_state;
use phoenixdeck_daemon::actions::state::{profile_uses_radios, read_live_snapshot};
use phoenixdeck_daemon::actions::ActionRegistry;
use phoenixdeck_daemon::assets::{AssetManager, Win32WallpaperSource};
use phoenixdeck_daemon::config::{AppConfig, ProfileStore};
use phoenixdeck_daemon::core::models::{ActiveContext, HostPowerState, TelemetrySnapshot};
use phoenixdeck_daemon::power::spawn_power_watcher;
use phoenixdeck_daemon::tablet::connect_usb_tablet;
use phoenixdeck_daemon::telemetry::TelemetryHub;
use phoenixdeck_daemon::transport::{bind_and_serve, AppState, StateChannels};
use phoenixdeck_daemon::watcher::windows::{run_window_list_watcher, Win32WindowListProvider};
use phoenixdeck_daemon::watcher::{run_watcher_loop, Win32ForegroundProvider};
use tokio::sync::{watch, RwLock};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use paths::{resolve_profiles_dir, resolve_studio_dir};
use runtime::{
    run_audio_watcher, run_live_state_watcher, run_telemetry_watcher, run_usb_bridge_watcher,
    run_wallpaper_watcher,
};

fn is_already_running(bind_addr: &str) -> bool {
    bind_addr
        .parse::<SocketAddr>()
        .ok()
        .is_some_and(|addr| TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok())
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let args: Vec<String> = std::env::args().collect();
    let has_flag = |f: &str| args.iter().any(|a| a == f);
    let (show_token, no_tray, no_browser) = (has_flag("--show-token"), has_flag("--no-tray"), has_flag("--no-browser"));
    let open_studio = has_flag("--open-studio") || (!no_browser && !cfg!(debug_assertions));

    let config_dir = AppConfig::resolve_config_dir().context("resolving config dir")?;
    let (config, newly_created, config_path) = AppConfig::load_or_create(&config_dir).context("loading config.json")?;
    if is_already_running(&config.bind_addr) {
        if !no_browser { tray::open_studio_in_browser(&config.bind_addr); }
        return Ok(());
    }
    let config = Arc::new(config);

    let profiles_dir = resolve_profiles_dir();
    let initial_store = ProfileStore::load_from_dir(&profiles_dir).context("loading profile store")?;
    let profiles_count = initial_store.len();
    let initial_default = initial_store.default_profile().clone();
    let profiles = Arc::new(RwLock::new(initial_store));
    let actions = Arc::new(ActionRegistry::with_builtins());
    let assets = Arc::new(AssetManager::new(Arc::new(Win32WallpaperSource), Some(profiles_dir.join("assets"))));
    let window_provider = Arc::new(Win32WindowListProvider::new(Arc::clone(&assets)));

    let initial_ctx = ActiveContext {
        exe_name: String::new(), window_title: String::new(),
        profile_id: initial_default.id.clone(), profile_name: initial_default.name.clone(),
    };
    let (context_tx, context_rx) = watch::channel(initial_ctx);
    let initial_audio = tokio::task::spawn_blocking(read_system_audio_state).await.unwrap_or_default();
    let (audio_tx, audio_rx) = watch::channel(initial_audio);
    let (asset_rev_tx, asset_rev_rx) = watch::channel(0u64);
    let (profiles_rev_tx, profiles_rev_rx) = watch::channel(0u64);
    let (windows_tx, windows_rx) = watch::channel(Vec::new());
    let initial_include_radios = profile_uses_radios(&initial_default);
    let initial_live = tokio::task::spawn_blocking(move || read_live_snapshot(initial_include_radios, None)).await.unwrap_or_default();
    let (live_state_tx, live_state_rx) = watch::channel(initial_live);
    let (telemetry_tx, telemetry_rx) = watch::channel(TelemetrySnapshot::default());
    let (power_tx, power_rx) = watch::channel(HostPowerState::active());
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let telemetry_hub = Arc::new(Mutex::new(
        tokio::task::spawn_blocking(TelemetryHub::with_builtins).await.unwrap_or_else(|_| TelemetryHub::from_providers(Vec::new())),
    ));

    let watcher_handle = tokio::spawn(run_watcher_loop(
        Arc::new(Win32ForegroundProvider), Arc::clone(&profiles), Duration::from_millis(config.poll_interval_ms),
        context_tx, profiles_rev_rx.clone(), shutdown_rx.clone(),
    ));
    let audio_watcher_handle = tokio::spawn(run_audio_watcher(audio_tx.clone(), shutdown_rx.clone()));
    let wallpaper_watcher_handle = tokio::spawn(run_wallpaper_watcher(Arc::clone(&assets), asset_rev_tx.clone(), shutdown_rx.clone()));
    let window_list_handle = tokio::spawn(run_window_list_watcher(
        Arc::clone(&window_provider) as _, Duration::from_millis(500), windows_tx.clone(), shutdown_rx.clone(),
    ));

    let studio_dir = resolve_studio_dir();
    let state = Arc::new(
        AppState::new(
            Arc::clone(&config), Arc::clone(&profiles), actions, assets, window_provider,
            StateChannels {
                context_rx: context_rx.clone(), audio_tx, audio_rx, asset_rev_tx, asset_rev_rx,
                profiles_rev_tx, profiles_rev_rx, windows_tx, windows_rx, live_state_tx: live_state_tx.clone(),
                live_state_rx, telemetry_rx, power_tx: power_tx.clone(), power_rx,
            },
        )
        .with_config_path(config_path.clone())
        .with_studio_dir(studio_dir.clone()),
    );

    let telemetry_handle = tokio::spawn(run_telemetry_watcher(telemetry_hub, Arc::clone(&state.telemetry_thresholds), telemetry_tx, shutdown_rx.clone()));
    let live_state_handle = tokio::spawn(run_live_state_watcher(Arc::clone(&profiles), Arc::clone(&state.global_defaults), context_rx, live_state_tx, shutdown_rx.clone()));
    let usb_handle = tokio::spawn(run_usb_bridge_watcher(config.bind_addr.clone(), config.pairing_token.clone(), Arc::clone(&state.devices), shutdown_rx.clone()));
    let power_handle = spawn_power_watcher(power_tx.clone(), shutdown_rx.clone());
    let tray_handle = (!no_tray).then(|| tray::spawn_tray(config.bind_addr.clone(), config.pairing_token.clone(), shutdown_tx.clone(), shutdown_rx.clone())).flatten();

    let token_display = if show_token || newly_created {
        config.pairing_token.clone()
    } else {
        let prefix: String = config.pairing_token.chars().take(8).collect();
        format!("{prefix}... (pass --show-token or read {})", config_path.display())
    };
    info!(bind_addr = %config.bind_addr, profiles_loaded = profiles_count, profiles_dir = %profiles_dir.display(), pairing_token = %token_display, "NWD: OpenTouchBar daemon ready");

    if open_studio {
        let (addr, tok) = (config.bind_addr.clone(), config.pairing_token.clone());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(450)).await;
            tray::open_studio_in_browser(&addr);
            let _ = tokio::task::spawn_blocking(move || connect_usb_tablet(&addr, &tok)).await;
        });
    }

    let (shutdown_tx_sig, mut shutdown_srv_rx) = (shutdown_tx.clone(), shutdown_rx.clone());
    let power_tx_shutdown = power_tx.clone();
    let server_res = bind_and_serve(&config.bind_addr, state, async move {
        tokio::select! {
            ctrl = tokio::signal::ctrl_c() => { if let Err(err) = ctrl { error!(error = %err, "Ctrl+C error"); } }
            _ = async { while !*shutdown_srv_rx.borrow() { if shutdown_srv_rx.changed().await.is_err() { break; } } } => {}
        }
        let _ = power_tx_shutdown.send_if_modified(|cur| {
            if !cur.is_power_transition() {
                *cur = HostPowerState::shutdown();
                true
            } else {
                false
            }
        });
        tokio::time::sleep(Duration::from_millis(120)).await;
        let _ = shutdown_tx_sig.send(true);
    }).await;

    let _ = shutdown_tx.send(true);
    let _ = watcher_handle.await;
    let _ = audio_watcher_handle.await;
    let _ = live_state_handle.await;
    let _ = wallpaper_watcher_handle.await;
    let _ = window_list_handle.await;
    let _ = telemetry_handle.await;
    let _ = usb_handle.await;
    if let Some(h) = power_handle { let _ = h.join(); }
    if let Some(h) = tray_handle { let _ = h.join(); }

    server_res.context("running transport server")?;
    Ok(())
}
