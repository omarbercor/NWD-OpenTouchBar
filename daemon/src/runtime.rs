use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use phoenixdeck_daemon::actions::audio::read_system_audio_state;
use phoenixdeck_daemon::actions::state::{
    profile_uses_browser_nav, profile_uses_radios, read_live_snapshot,
};
use phoenixdeck_daemon::assets::AssetManager;
use phoenixdeck_daemon::config::ProfileStore;
use phoenixdeck_daemon::core::models::{
    resolve_effective_profile, ActiveContext, ConnectedDevice, GlobalDefaults, LiveSystemSnapshot,
    SystemAudioState, TelemetrySnapshot, TelemetryThresholds,
};
use phoenixdeck_daemon::tablet::{connect_usb_tablet, ensure_usb_reverse_if_ready};
use phoenixdeck_daemon::telemetry::TelemetryHub;
use tokio::sync::{watch, RwLock};
use tracing::info;

pub async fn run_telemetry_watcher(
    hub: Arc<Mutex<TelemetryHub>>,
    thresholds: Arc<RwLock<TelemetryThresholds>>,
    telemetry_tx: watch::Sender<TelemetrySnapshot>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(Duration::from_millis(1000));
    let mut last_snap = telemetry_tx.borrow().clone();

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ticker.tick() => {
                let current_thresholds = thresholds.read().await.clone();
                let hub_ref = Arc::clone(&hub);
                if let Ok(next_snap) = tokio::task::spawn_blocking(move || {
                    match hub_ref.lock() {
                        Ok(mut guard) => Some(guard.collect_snapshot(&current_thresholds)),
                        Err(_) => None,
                    }
                })
                .await
                .map(|opt| opt.unwrap_or_default())
                {
                    if !next_snap.metrics.is_empty() && next_snap != last_snap {
                        let _ = telemetry_tx.send(next_snap.clone());
                        last_snap = next_snap;
                    }
                }
            }
        }
    }
}

pub async fn run_audio_watcher(
    audio_tx: watch::Sender<SystemAudioState>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(Duration::from_millis(750));
    let mut last_state = *audio_tx.borrow();

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ticker.tick() => {
                if let Ok(next_state) = tokio::task::spawn_blocking(read_system_audio_state).await {
                    if next_state != last_state {
                        let _ = audio_tx.send(next_state);
                        last_state = next_state;
                    }
                }
            }
        }
    }
}

pub async fn run_live_state_watcher(
    profiles: Arc<RwLock<ProfileStore>>,
    globals: Arc<RwLock<GlobalDefaults>>,
    context_rx: watch::Receiver<ActiveContext>,
    live_state_tx: watch::Sender<LiveSystemSnapshot>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(Duration::from_millis(750));
    let mut last_live = live_state_tx.borrow().clone();

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ticker.tick() => {
                let ctx = context_rx.borrow().clone();
                let current_globals = globals.read().await.clone();
                let (include_radios, include_browser_nav) = {
                    let guard = profiles.read().await;
                    let target = guard.get(&ctx.profile_id).unwrap_or_else(|| guard.default_profile());
                    let resolved = resolve_effective_profile(target, &current_globals);
                    (profile_uses_radios(&resolved), profile_uses_browser_nav(&resolved))
                };
                let nav_exe = include_browser_nav.then_some(ctx.exe_name);
                if let Ok(next_live) = tokio::task::spawn_blocking(move || {
                    read_live_snapshot(include_radios, nav_exe.as_deref())
                }).await {
                    if next_live != last_live {
                        let _ = live_state_tx.send(next_live.clone());
                        last_live = next_live;
                    }
                }
            }
        }
    }
}

pub async fn run_wallpaper_watcher(
    assets: Arc<AssetManager>,
    asset_rev_tx: watch::Sender<u64>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(Duration::from_secs(5));
    let mut last_fp = tokio::task::spawn_blocking({
        let a = Arc::clone(&assets);
        move || a.wallpaper_fingerprint()
    })
    .await
    .ok()
    .flatten();
    let mut rev: u64 = 0;

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ticker.tick() => {
                let a = Arc::clone(&assets);
                if let Ok(next_fp) = tokio::task::spawn_blocking(move || a.wallpaper_fingerprint()).await {
                    if next_fp != last_fp {
                        last_fp = next_fp;
                        rev = rev.wrapping_add(1);
                        let _ = asset_rev_tx.send(rev);
                        info!(revision = rev, "Desktop wallpaper change detected");
                    }
                }
            }
        }
    }
}

pub async fn run_usb_bridge_watcher(
    bind_addr: String,
    pairing_token: String,
    devices: Arc<RwLock<HashMap<String, ConnectedDevice>>>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(Duration::from_secs(5));
    let mut last_ready = false;

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() { break; }
            }
            _ = ticker.tick() => {
                if !devices.read().await.is_empty() {
                    last_ready = true;
                    continue;
                }
                let addr = bind_addr.clone();
                let tok = pairing_token.clone();
                let was_ready = last_ready;
                if let Ok(ready) = tokio::task::spawn_blocking(move || {
                    let ok = ensure_usb_reverse_if_ready(&addr);
                    if ok && !was_ready {
                        let _ = connect_usb_tablet(&addr, &tok);
                    }
                    ok
                }).await {
                    if ready && !last_ready {
                        info!("USB Android device detected; adb reverse tunnel ready and tablet awakened");
                    }
                    last_ready = ready;
                }
            }
        }
    }
}
