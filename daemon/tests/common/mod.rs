#![allow(dead_code)]

use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

use anyhow::Result;
use axum::body::Body;
use axum::http::{header, Request};
use futures_util::{SinkExt, StreamExt};
use image::RgbImage;
use phoenixdeck_daemon::actions::{ActionPlugin, ActionRegistry};
use phoenixdeck_daemon::assets::{AssetManager, WallpaperSource};
use phoenixdeck_daemon::config::{AppConfig, ProfileStore};
use phoenixdeck_daemon::core::models::{
    ActionConfig, ActiveContext, HostPowerState, LiveSystemSnapshot, OpenWindow, SystemAudioState,
    TelemetrySnapshot,
};
use phoenixdeck_daemon::core::protocol::{ClientMessage, ServerMessage, PROTOCOL_VERSION};
use phoenixdeck_daemon::transport::{build_router, AppState, StateChannels};
use phoenixdeck_daemon::watcher::windows::WindowListProvider;
use tempfile::TempDir;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{watch, RwLock};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

struct MockShortcutPlugin(Arc<AtomicUsize>);
impl ActionPlugin for MockShortcutPlugin {
    fn kind(&self) -> &'static str { "shortcut" }
    fn execute(&self, _action: &ActionConfig) -> Result<()> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

struct MockWallpaperSource(PathBuf);
impl WallpaperSource for MockWallpaperSource {
    fn current_wallpaper_path(&self) -> Option<PathBuf> { Some(self.0.clone()) }
}

struct MockWindowListProvider {
    last_focused: Arc<AtomicU64>,
}
impl WindowListProvider for MockWindowListProvider {
    fn list_open_windows(&self) -> Vec<OpenWindow> {
        vec![OpenWindow {
            hwnd: 42,
            exe_name: "opera.exe".to_string(),
            title: "Opera".to_string(),
            is_active: true,
            icon_asset: None,
            icon_hash: None,
            has_audio: false,
            audio_muted: false,
        }]
    }
    fn focus_window(&self, hwnd: u64) -> Result<()> {
        self.last_focused.store(hwnd, Ordering::SeqCst);
        Ok(())
    }
}

pub struct TestHarness {
    pub _dir: TempDir,
    pub state: Arc<AppState>,
    pub ctx_tx: watch::Sender<ActiveContext>,
    pub _asset_tx: watch::Sender<u64>,
    pub _windows_tx: watch::Sender<Vec<OpenWindow>>,
    pub live_tx: watch::Sender<LiveSystemSnapshot>,
    pub telemetry_tx: watch::Sender<TelemetrySnapshot>,
    pub power_tx: watch::Sender<HostPowerState>,
    pub shortcut_calls: Arc<AtomicUsize>,
    pub last_focused_hwnd: Arc<AtomicU64>,
}

pub fn setup_state() -> TestHarness {
    let dir = TempDir::new().expect("temp dir");
    let (cfg_dir, prof_dir) = (dir.path().join("cfg"), dir.path().join("profiles"));
    fs::create_dir_all(&prof_dir).expect("create profiles dir");

    fs::write(
        prof_dir.join("default.json"),
        r##"{"schema_version":1,"id":"default","name":"Desktop Default","grid":{"rows":2,"cols":4},"theme":{"background_mode":"desktop_wallpaper","background_asset":"desktop_wallpaper.jpg","accent_color":"#FF5A1F"},"items":[{"id":"btn_copy","row":0,"col":0,"type":"button","label":"COPY","action":{"kind":"shortcut","keys":["Ctrl","C"]}}]}"##,
    ).expect("write default");
    fs::write(
        prof_dir.join("vscode.json"),
        r##"{"schema_version":1,"id":"vscode","name":"VS Code","target_exe":"Code.exe","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#007ACC"}}"##,
    ).expect("write vscode");

    let wall_path = dir.path().join("desktop.png");
    let img = RgbImage::from_fn(240, 160, |x, y| image::Rgb([(x % 250) as u8, (y % 250) as u8, 90]));
    img.save(&wall_path).expect("save mock wallpaper");

    let (cfg, _, _) = AppConfig::load_or_create(&cfg_dir).expect("load config");
    let profiles = Arc::new(RwLock::new(ProfileStore::load_from_dir(&prof_dir).expect("load profiles")));
    let shortcut_calls = Arc::new(AtomicUsize::new(0));
    let mut actions = ActionRegistry::default();
    actions.register(Arc::new(MockShortcutPlugin(Arc::clone(&shortcut_calls))));
    let assets = Arc::new(AssetManager::new(Arc::new(MockWallpaperSource(wall_path)), Some(dir.path().join("assets"))));

    let last_focused_hwnd = Arc::new(AtomicU64::new(0));
    let window_provider = Arc::new(MockWindowListProvider { last_focused: Arc::clone(&last_focused_hwnd) });

    let (ctx_tx, context_rx) = watch::channel(ActiveContext::default());
    let (audio_tx, audio_rx) = watch::channel(SystemAudioState::default());
    let (asset_rev_tx, asset_rev_rx) = watch::channel(0u64);
    let (profiles_rev_tx, profiles_rev_rx) = watch::channel(0u64);
    let (windows_tx, windows_rx) = watch::channel(window_provider.list_open_windows());
    let (live_tx, live_state_rx) = watch::channel(LiveSystemSnapshot::default());
    let (telemetry_tx, telemetry_rx) = watch::channel(TelemetrySnapshot::default());
    let (power_tx, power_rx) = watch::channel(HostPowerState::active());
    let channels = StateChannels {
        context_rx,
        audio_tx,
        audio_rx,
        asset_rev_tx: asset_rev_tx.clone(),
        asset_rev_rx,
        profiles_rev_tx,
        profiles_rev_rx,
        windows_tx: windows_tx.clone(),
        windows_rx,
        live_state_tx: live_tx.clone(),
        live_state_rx,
        telemetry_rx,
        power_tx: power_tx.clone(),
        power_rx,
    };
    let state = Arc::new(
        AppState::new(Arc::new(cfg), profiles, Arc::new(actions), assets, window_provider, channels)
            .with_config_path(cfg_dir.join("config.json")),
    );
    TestHarness { _dir: dir, state, ctx_tx, _asset_tx: asset_rev_tx, _windows_tx: windows_tx, live_tx, telemetry_tx, power_tx, shortcut_calls, last_focused_hwnd }
}

pub async fn spawn_test_server(state: Arc<AppState>) -> (SocketAddr, watch::Sender<bool>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind test listener");
    let addr = listener.local_addr().expect("local addr");
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let router = build_router(state);
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).with_graceful_shutdown(async move { let _ = shutdown_rx.changed().await; }).await;
    });
    (addr, shutdown_tx)
}

pub async fn recv_server_msg(ws: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> ServerMessage {
    loop {
        let frame = ws.next().await.expect("stream item").expect("valid ws frame");
        if matches!(frame, WsMessage::Ping(_) | WsMessage::Pong(_)) {
            continue;
        }
        let text = frame.into_text().expect("text frame");
        return serde_json::from_str(&text).expect("valid ServerMessage JSON");
    }
}

pub async fn connect_and_drain_sync(
    addr: SocketAddr,
    token: &str,
    device_id: &str,
) -> WebSocketStream<MaybeTlsStream<TcpStream>> {
    let (mut ws, _) = connect_async(format!("ws://{addr}/ws")).await.expect("connect ws");
    let hello = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        token: token.to_string(),
        device_id: device_id.to_string(),
        device_model: "Lenovo TB-7504X".to_string(),
        android_sdk: 24,
        screen: "1024x600".to_string(),
    };
    ws.send(WsMessage::Text(serde_json::to_string(&hello).expect("serialize").into())).await.expect("send hello");
    for _ in 0..7 {
        let _ = recv_server_msg(&mut ws).await;
    }
    ws
}

pub fn authed_request(method: &str, uri: &str, token: &str, body: Body) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, "127.0.0.1:9120")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(body)
        .expect("build request")
}
