package com.phoenixdeck.client.ui;

import android.app.Activity;
import android.os.Handler;
import android.os.Looper;

import com.phoenixdeck.client.model.PowerStateModel;
import com.phoenixdeck.client.network.DeckUiState;
import com.phoenixdeck.client.system.ScreenController;
import com.phoenixdeck.client.system.ScreenController.DisplayMode;

/**
 * Coordinates power transitions, automatic countdown into screen-off blackout, and blackout peek.
 */
final class PowerDisplayCoordinator {

    private static final long BLACKOUT_PEEK_MS = 10_000L;

    private final Activity activity;
    private final PowerOverlayView overlay;
    private final Handler handler = new Handler(Looper.getMainLooper());

    private DeckUiState latestState = DeckUiState.initial();
    private DisplayMode currentDisplayMode = DisplayMode.ACTIVE;
    private String activeTransitionKey = "";
    private boolean transitionExpired;
    private boolean blackoutPeekActive;

    private final Runnable transitionTimeoutTask = () -> {
        transitionExpired = true;
        apply(latestState);
    };
    private final Runnable endBlackoutPeekTask = () -> {
        blackoutPeekActive = false;
        apply(latestState);
    };

    PowerDisplayCoordinator(Activity activity, PowerOverlayView overlay) {
        this.activity = activity;
        this.overlay = overlay;
    }

    void apply(DeckUiState state) {
        this.latestState = state;
        PowerStateModel ps = state.powerState;

        if (!ps.isTransition()) {
            activeTransitionKey = "";
            transitionExpired = false;
            handler.removeCallbacks(transitionTimeoutTask);
        } else {
            String key = ps.state + "|" + ps.idleMode;
            if (!key.equals(activeTransitionKey)) {
                activeTransitionKey = key;
                transitionExpired = false;
                blackoutPeekActive = false;
                handler.removeCallbacks(endBlackoutPeekTask);
                handler.removeCallbacks(transitionTimeoutTask);
                long durationMs = ps.transitionDurationMs();
                if (durationMs > 0L) {
                    handler.postDelayed(transitionTimeoutTask, durationMs);
                } else {
                    transitionExpired = true;
                }
            }
        }

        boolean inEffectiveBlackout = ps.isBlackout() || (ps.isTransition() && transitionExpired);
        if (!inEffectiveBlackout && blackoutPeekActive) {
            blackoutPeekActive = false;
            handler.removeCallbacks(endBlackoutPeekTask);
        }

        DisplayMode targetMode;
        if (inEffectiveBlackout && !blackoutPeekActive) {
            targetMode = DisplayMode.BLACKOUT;
        } else if (ps.isTransition() && !transitionExpired) {
            targetMode = DisplayMode.POWER_TRANSITION;
        } else if (ps.isLocked()) {
            targetMode = DisplayMode.LOCK_SCREENSAVER;
        } else {
            targetMode = DisplayMode.ACTIVE;
        }

        if (targetMode != currentDisplayMode) {
            DisplayMode prev = currentDisplayMode;
            currentDisplayMode = targetMode;
            ScreenController.applyDisplayMode(activity, targetMode, prev);
        }
        overlay.render(targetMode, ps, state.assetRevision);
    }

    void triggerBlackoutPeek() {
        PowerStateModel ps = latestState.powerState;
        boolean inEffectiveBlackout = ps.isBlackout() || (ps.isTransition() && transitionExpired);
        if (!inEffectiveBlackout) return;
        blackoutPeekActive = true;
        handler.removeCallbacks(endBlackoutPeekTask);
        handler.postDelayed(endBlackoutPeekTask, BLACKOUT_PEEK_MS);
        apply(latestState);
    }

    void clearPeekOnReconnectIntent() {
        if (blackoutPeekActive) {
            blackoutPeekActive = false;
            handler.removeCallbacks(endBlackoutPeekTask);
        }
    }

    void destroy() {
        handler.removeCallbacks(transitionTimeoutTask);
        handler.removeCallbacks(endBlackoutPeekTask);
    }
}
