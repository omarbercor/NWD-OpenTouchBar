package com.phoenixdeck.client.ui;

import android.app.Activity;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.util.DisplayMetrics;

import com.phoenixdeck.client.network.DaemonConnectionManager;
import com.phoenixdeck.client.network.DeckUiState;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.storage.ProfileCache;
import com.phoenixdeck.client.storage.TokenStore;
import com.phoenixdeck.client.system.ScreenController;
import com.phoenixdeck.client.ui.input.KeyboardOverlayView;
import com.phoenixdeck.client.ui.input.TouchpadOverlayView;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Thin Activity coordinating lifecycle, intent token updates, and the 4-zone shell layout.
 */
public final class MainActivity extends Activity {

    private static final String EXTRA_TOKEN = "token";

    private TokenStore tokenStore;
    private DaemonConnectionManager connectionManager;
    private DeckShellLayout shellLayout;
    private DeckGridRenderer gridRenderer;
    private RightSidebarRenderer sidebarRenderer;
    private PowerDisplayCoordinator powerCoordinator;
    private ThemeTokens lastTokens = ThemeTokens.fromProfile(null);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        ScreenController.applyActiveKioskMode(this);

        tokenStore = new TokenStore(this);
        AssetCache assetCache = new AssetCache(this);
        String intentToken = extractIntentToken(getIntent());
        if (intentToken != null) tokenStore.saveToken(intentToken);

        DisplayMetrics metrics = readDisplayMetrics();
        shellLayout = new DeckShellLayout(
                this, ThemeTokens.fromProfile(null), assetCache,
                new TopTabsBarView.Callbacks() {
                    @Override public void onWindowTabClick(long hwnd) {
                        if (connectionManager != null) connectionManager.focusWindow(hwnd);
                    }
                    @Override public void onWindowCloseClick(long hwnd) {
                        if (connectionManager != null) connectionManager.closeWindow(hwnd);
                    }
                    @Override public void onWindowMuteClick(String exeName) {
                        if (connectionManager != null) connectionManager.toggleAppMute(exeName);
                    }
                },
                new BottomStatusBarView.Callbacks() {
                    @Override public void onStatusClick() { openTokenDialog(); }
                    @Override public void onTouchpadClick() { openTouchpad(); }
                    @Override public void onKeyboardClick() { openKeyboard(); }
                });
        powerCoordinator = new PowerDisplayCoordinator(this, shellLayout.powerOverlay);
        shellLayout.powerOverlay.setOnBlackoutTapListener(powerCoordinator::triggerBlackoutPeek);
        setContentView(shellLayout.rootFrame);

        connectionManager = new DaemonConnectionManager(
                new ProfileCache(this), assetCache, resolveDeviceId(),
                Build.MODEL != null ? Build.MODEL : "Android Tablet", Build.VERSION.SDK_INT,
                metrics.widthPixels, metrics.heightPixels, this::renderState);
        shellLayout.initInputOverlays(
                this, lastTokens, connectionManager,
                new TouchpadOverlayView.Callbacks() {
                    @Override public void onSwitchToKeyboard() { openKeyboard(); }
                    @Override public void onClosed() { ScreenController.applyImmersiveFlags(MainActivity.this); }
                },
                new KeyboardOverlayView.Callbacks() {
                    @Override public void onSwitchToTouchpad() { openTouchpad(); }
                    @Override public void onClosed() { ScreenController.applyImmersiveFlags(MainActivity.this); }
                });

        DeckGridRenderer.Callbacks actionCallbacks = new DeckGridRenderer.Callbacks() {
            @Override public void onButtonClick(String profileId, String itemId) {
                connectionManager.triggerAction(profileId, itemId);
            }
            @Override public void onSliderChanged(String profileId, String itemId, int value, boolean isFinal) {
                connectionManager.setSliderValue(profileId, itemId, value, isFinal);
            }
        };

        gridRenderer = new DeckGridRenderer(this, shellLayout.mainCanvas, assetCache, actionCallbacks);
        gridRenderer.setOnPageStateListener(shellLayout.bottomBar::renderPageDots);
        shellLayout.bottomBar.setOnPageSelectedListener(gridRenderer::selectPage);
        sidebarRenderer = new RightSidebarRenderer(this, shellLayout.rightSidebar, assetCache, actionCallbacks);

        shellLayout.bottomBar.startClock();
        connectionManager.start(tokenStore.getToken());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        String intentToken = extractIntentToken(intent);
        if (intentToken != null) {
            tokenStore.saveToken(intentToken);
            if (powerCoordinator != null) powerCoordinator.clearPeekOnReconnectIntent();
            if (connectionManager != null) connectionManager.updateTokenAndReconnect(intentToken);
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) ScreenController.applyImmersiveFlags(this);
    }

    @Override
    protected void onDestroy() {
        closeInputOverlays();
        if (powerCoordinator != null) powerCoordinator.destroy();
        if (shellLayout != null) shellLayout.bottomBar.stopClock();
        if (connectionManager != null) connectionManager.stop();
        super.onDestroy();
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (shellLayout != null && (shellLayout.keyboardOverlay.isShowing() || shellLayout.touchpadOverlay.isShowing())) {
            closeInputOverlays();
            return;
        }
        super.onBackPressed();
    }

    private void renderState(DeckUiState state) {
        ThemeTokens tokens = ThemeTokens.fromProfile(state.activeProfile);
        lastTokens = tokens;
        shellLayout.updateBackgroundLayer(state.activeProfile, state.assetRevision);
        shellLayout.topTabsBar.render(state.openWindows, tokens, state.assetRevision);
        if (gridRenderer != null) {
            gridRenderer.render(state.activeProfile, state.audioState, state.itemStates, tokens, state.assetRevision);
        }
        if (sidebarRenderer != null) {
            sidebarRenderer.render(state.activeProfile, state.audioState, state.itemStates, tokens, state.assetRevision);
        }
        shellLayout.bottomBar.render(state.telemetry, state.mediaState, state.status, state.statusDetail, tokens);
        if (state.powerState.isBlackout() || state.powerState.isLocked() || state.powerState.isTransition()) {
            closeInputOverlays();
        }
        if (powerCoordinator != null) {
            powerCoordinator.apply(state);
        }
    }

    private void openTouchpad() {
        if (shellLayout == null || shellLayout.touchpadOverlay == null) return;
        shellLayout.keyboardOverlay.hide();
        shellLayout.touchpadOverlay.show(lastTokens);
    }

    private void openKeyboard() {
        if (shellLayout == null || shellLayout.keyboardOverlay == null) return;
        shellLayout.touchpadOverlay.hide();
        shellLayout.keyboardOverlay.show(lastTokens);
    }

    private void closeInputOverlays() {
        if (shellLayout == null) return;
        if (shellLayout.touchpadOverlay != null) shellLayout.touchpadOverlay.hide();
        if (shellLayout.keyboardOverlay != null) shellLayout.keyboardOverlay.hide();
    }

    private void openTokenDialog() {
        PairingTokenDialog.show(this, tokenStore.getToken(), entered -> {
            tokenStore.saveToken(entered);
            if (connectionManager != null) connectionManager.updateTokenAndReconnect(entered);
        });
    }

    private static String extractIntentToken(Intent intent) {
        String raw = intent != null ? intent.getStringExtra(EXTRA_TOKEN) : null;
        String trimmed = raw != null ? raw.trim() : "";
        return trimmed.isEmpty() ? null : trimmed;
    }

    @SuppressWarnings("deprecation")
    private DisplayMetrics readDisplayMetrics() {
        DisplayMetrics metrics = new DisplayMetrics();
        getWindowManager().getDefaultDisplay().getRealMetrics(metrics);
        return metrics;
    }

    private String resolveDeviceId() {
        String androidId = Settings.Secure.getString(getContentResolver(), Settings.Secure.ANDROID_ID);
        return (androidId != null && !androidId.trim().isEmpty())
                ? "android-" + androidId.trim()
                : "android-tablet";
    }
}
