package com.phoenixdeck.client.network;

import android.os.Handler;
import android.os.Looper;

import com.phoenixdeck.client.model.OpenWindowModel;
import com.phoenixdeck.client.model.PowerStateModel;
import com.phoenixdeck.client.model.ProfileModel;
import com.phoenixdeck.client.network.DeckUiState.Status;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.storage.ProfileCache;
import com.phoenixdeck.client.ui.input.RemoteInputSender;

import org.json.JSONException;
import org.json.JSONObject;

import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Manages background WebSocket lifecycle, profile/asset sync, window list, and outbound triggers.
 */
public final class DaemonConnectionManager implements RemoteInputSender {

    public static final String DAEMON_HOST = "127.0.0.1";
    public static final int DAEMON_PORT = 9120;
    public static final String DAEMON_WS_PATH = "/ws";
    private static final int PROTOCOL_VERSION = 1;
    private static final long RECONNECT_DELAY_MS = 2000L;
    private static final long SLIDER_THROTTLE_MS = 35L;
    private static final long DISCONNECT_BLACKOUT_DELAY_MS = 4000L;

    public interface StateListener { void onStateChanged(DeckUiState state); }

    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private final ExecutorService sendExecutor = Executors.newSingleThreadExecutor();
    private final ExecutorService assetExecutor = Executors.newSingleThreadExecutor();
    private final Map<String, String> manifestHashes = new ConcurrentHashMap<>();
    private final AtomicInteger assetRevision = new AtomicInteger(0);
    private final ProfileCache profileCache;
    private final AssetCache assetCache;
    private final StateListener listener;
    private final String deviceId, deviceModel;
    private final int androidSdk, screenWidth, screenHeight;
    private volatile boolean running;
    private volatile boolean hadConnectedOnce;
    private volatile String token = "";
    private volatile Rfc6455WebSocketClient activeClient;
    private Thread workerThread;
    private long lastSliderSendMs;
    private volatile DeckUiState currentState = DeckUiState.initial();
    private final Runnable disconnectBlackoutTask = () -> {
        DeckUiState snap = currentState;
        if (running && snap.status != Status.CONNECTED
                && !snap.powerState.isBlackout() && !snap.powerState.isTransition()) {
            publishState(snap.withPowerState(PowerStateModel.OFFLINE_BLACKOUT, assetRevision.get()));
        }
    };

    public DaemonConnectionManager(
            ProfileCache profileCache, AssetCache assetCache, String deviceId, String deviceModel,
            int androidSdk, int screenWidth, int screenHeight, StateListener listener) {
        this.profileCache = profileCache; this.assetCache = assetCache;
        this.deviceId = deviceId; this.deviceModel = deviceModel;
        this.androidSdk = androidSdk; this.screenWidth = screenWidth;
        this.screenHeight = screenHeight; this.listener = listener;
    }

    public synchronized void start(String pairingToken) {
        this.token = pairingToken != null ? pairingToken.trim() : "";
        if (running) return;
        running = true;
        workerThread = new Thread(this::connectionLoop, "phoenixdeck-ws");
        workerThread.start();
    }

    public synchronized void updateTokenAndReconnect(String newToken) {
        String trimmed = newToken != null ? newToken.trim() : "";
        if (trimmed.equals(this.token) && currentState.status == Status.CONNECTED) {
            return;
        }
        this.token = trimmed;
        closeActiveClient();
    }
    public synchronized void stop() {
        running = false;
        mainHandler.removeCallbacks(disconnectBlackoutTask);
        closeActiveClient();
        sendExecutor.shutdownNow();
        assetExecutor.shutdownNow();
    }
    private void closeActiveClient() { Rfc6455WebSocketClient c = activeClient; if (c != null) c.close(); if (workerThread != null) workerThread.interrupt(); }

    public void triggerAction(String profileId, String itemId) { sendJsonAsync(OutboundMessageBuilder.triggerAction(profileId, itemId)); }
    public void focusWindow(long hwnd) { sendJsonAsync(OutboundMessageBuilder.focusWindow(hwnd)); }
    public void closeWindow(long hwnd) { sendJsonAsync(OutboundMessageBuilder.closeWindow(hwnd)); }
    public void toggleAppMute(String exeName) { sendJsonAsync(OutboundMessageBuilder.toggleAppMute(exeName)); }
    @Override public void sendMouseMove(int dx, int dy) { sendJsonAsync(OutboundMessageBuilder.mouseMove(dx, dy)); }
    @Override public void sendMouseButton(String button, String event) { sendJsonAsync(OutboundMessageBuilder.mouseButton(button, event)); }
    @Override public void sendMouseScroll(int dx, int dy) { sendJsonAsync(OutboundMessageBuilder.mouseScroll(dx, dy)); }
    @Override public void sendTextInput(String text) { sendJsonAsync(OutboundMessageBuilder.textInput(text)); }
    @Override public void sendKeyInput(String key, List<String> modifiers) { sendJsonAsync(OutboundMessageBuilder.keyInput(key, modifiers)); }
    public void setSliderValue(String profileId, String itemId, int value, boolean immediate) {
        long now = System.currentTimeMillis();
        if (!immediate && (now - lastSliderSendMs) < SLIDER_THROTTLE_MS) return;
        lastSliderSendMs = now;
        sendJsonAsync(OutboundMessageBuilder.setValue(profileId, itemId, value));
    }

    private void sendJsonAsync(String raw) {
        if (raw == null) return;
        sendExecutor.execute(() -> { Rfc6455WebSocketClient c = activeClient; if (c != null) c.sendText(raw); });
    }

    private void connectionLoop() {
        while (running) {
            String activeToken = this.token;
            if (activeToken.isEmpty()) { publishStatus(Status.NEEDS_TOKEN, "Needs token"); sleepQuietly(RECONNECT_DELAY_MS); continue; }
            publishStatus(Status.CONNECTING, "Connecting");
            final boolean[] authRejected = {false};
            Rfc6455WebSocketClient client = new Rfc6455WebSocketClient(
                    DAEMON_HOST, DAEMON_PORT, DAEMON_WS_PATH, new Rfc6455WebSocketClient.Listener() {
                        @Override public void onOpen() { sendHello(activeToken); }
                        @Override public void onTextMessage(String text) { if (handleServerMessage(text)) authRejected[0] = true; }
                        @Override public void onClosed(String reason) {
                            if (!authRejected[0] && running) publishStatus(Status.CONNECTING, "Reconnecting");
                            if (hadConnectedOnce && running
                                    && !currentState.powerState.isBlackout()
                                    && !currentState.powerState.isTransition()) {
                                mainHandler.removeCallbacks(disconnectBlackoutTask);
                                mainHandler.postDelayed(disconnectBlackoutTask, DISCONNECT_BLACKOUT_DELAY_MS);
                            }
                        }
                    });
            this.activeClient = client;
            client.connectAndListen();
            this.activeClient = null;
            if (running) sleepQuietly(authRejected[0] ? RECONNECT_DELAY_MS * 2 : RECONNECT_DELAY_MS);
        }
    }

    private void sendHello(String activeToken) {
        Rfc6455WebSocketClient client = this.activeClient;
        String hello = OutboundMessageBuilder.hello(PROTOCOL_VERSION, activeToken, deviceId, deviceModel, androidSdk, screenWidth, screenHeight);
        if (client != null && hello != null) client.sendText(hello);
    }

    private boolean handleServerMessage(String raw) {
        try {
            JSONObject msg = new JSONObject(raw);
            String type = msg.optString("type", "");
            if ("HELLO_ACK".equals(type)) {
                hadConnectedOnce = true;
                mainHandler.removeCallbacks(disconnectBlackoutTask);
                publishStatus(Status.CONNECTED, "Connected");
                return false;
            }
            if ("SYNC_MANIFEST".equals(type)) { handleSyncManifest(msg); return false; }
            if ("PROFILE_DATA".equals(type)) { handleProfileData(msg.optJSONObject("profile")); return false; }
            if ("SWITCH_PROFILE".equals(type)) { handleSwitchProfile(msg); return false; }
            if ("ERROR".equals(type)) {
                String code = msg.optString("code", "ERROR");
                boolean isAuth = "UNAUTHORIZED".equals(code);
                publishStatus(isAuth ? Status.AUTH_ERROR : Status.CONNECTING, isAuth ? "Auth error" : code);
                return isAuth;
            }
            DeckUiState next = ServerMessageParser.parseStateUpdate(type, msg, currentState, assetRevision.get());
            if (next != null) {
                if ("POWER_STATE".equals(type) && !next.powerState.isBlackout()) {
                    mainHandler.removeCallbacks(disconnectBlackoutTask);
                }
                if ("OPEN_WINDOWS".equals(type)) for (OpenWindowModel w : next.openWindows) ensureAssetAsync(w.iconAsset, w.iconHash);
                publishState(next);
            }
        } catch (JSONException ignored) {}
        return false;
    }

    private void handleSyncManifest(JSONObject msg) {
        for (Map.Entry<String, String> e : ServerMessageParser.parseManifestHashes(msg.optJSONArray("profiles"), "id").entrySet()) {
            manifestHashes.put(e.getKey(), e.getValue());
            if (!profileCache.hasMatchingHash(e.getKey(), e.getValue())) sendJsonAsync(OutboundMessageBuilder.requestProfile(e.getKey()));
        }
        for (Map.Entry<String, String> e : ServerMessageParser.parseManifestHashes(msg.optJSONArray("assets"), "filename").entrySet()) {
            ensureAssetAsync(e.getKey(), e.getValue());
        }
    }

    private void ensureAssetAsync(String filename, String hash) {
        if (filename == null || filename.isEmpty() || assetCache.hasMatchingHash(filename, hash)) return;
        final String activeToken = this.token;
        assetExecutor.execute(() -> {
            if (assetCache.downloadAsset(DAEMON_HOST, DAEMON_PORT, activeToken, filename, screenWidth, screenHeight, hash)) {
                publishState(currentState.withAssetRevision(assetRevision.incrementAndGet()));
            }
        });
    }

    private void handleProfileData(JSONObject profileJson) {
        if (profileJson == null) return;
        ProfileModel parsed = ProfileModel.fromJson(profileJson);
        profileCache.saveProfile(parsed.id, profileJson, manifestHashes.get(parsed.id));
        if (parsed.id.equals(currentState.profileId)) publishState(currentState.withActiveProfile(parsed.name, parsed, assetRevision.get()));
    }

    private void handleSwitchProfile(JSONObject msg) {
        String profileId = msg.optString("profile_id", "default");
        ProfileModel cached = profileCache.loadProfile(profileId);
        if (cached == null) sendJsonAsync(OutboundMessageBuilder.requestProfile(profileId));
        publishState(currentState.withSwitchedProfile(
                profileId, msg.optString("profile_name", profileId),
                msg.optString("active_exe", ""), msg.optString("window_title", ""), cached, assetRevision.get()));
    }

    private void publishStatus(Status status, String detail) { publishState(currentState.withStatus(status, detail, assetRevision.get())); }
    private void publishState(DeckUiState next) { this.currentState = next; mainHandler.post(() -> listener.onStateChanged(next)); }
    private static void sleepQuietly(long millis) { try { Thread.sleep(millis); } catch (InterruptedException ignored) {} }
}
