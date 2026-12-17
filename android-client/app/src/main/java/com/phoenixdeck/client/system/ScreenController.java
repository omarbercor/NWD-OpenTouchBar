package com.phoenixdeck.client.system;

import android.app.Activity;
import android.content.Context;
import android.os.PowerManager;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;

/**
 * Controls fullscreen kiosk mode, screen brightness dimming, and display wake/sleep behavior.
 */
public final class ScreenController {

    public enum DisplayMode {
        ACTIVE,
        LOCK_SCREENSAVER,
        POWER_TRANSITION,
        BLACKOUT
    }

    private static final float LOCK_DIM_BRIGHTNESS = 0.14f;
    private static final float TRANSITION_BRIGHTNESS = 0.24f;
    private static final float BLACKOUT_MIN_BRIGHTNESS = 0.01f;
    private static final long WAKE_PULSE_MS = 1500L;

    private ScreenController() {}

    public static void applyActiveKioskMode(Activity activity) {
        applyDisplayMode(activity, DisplayMode.ACTIVE, null);
    }

    @SuppressWarnings("deprecation")
    public static void applyDisplayMode(
            Activity activity, DisplayMode mode, DisplayMode previousMode) {
        Window window = activity.getWindow();
        WindowManager.LayoutParams lp = window.getAttributes();

        if (mode == DisplayMode.ACTIVE) {
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
                    | WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED
                    | WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON);
            lp.screenBrightness = WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE;
            if (previousMode == DisplayMode.BLACKOUT || previousMode == DisplayMode.POWER_TRANSITION) {
                pulseWakeDisplay(activity);
            }
        } else if (mode == DisplayMode.LOCK_SCREENSAVER) {
            window.clearFlags(WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON);
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            lp.screenBrightness = LOCK_DIM_BRIGHTNESS;
        } else if (mode == DisplayMode.POWER_TRANSITION) {
            window.clearFlags(WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON);
            window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            lp.screenBrightness = TRANSITION_BRIGHTNESS;
        } else {
            window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
                    | WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON);
            lp.screenBrightness = BLACKOUT_MIN_BRIGHTNESS;
        }

        window.setAttributes(lp);
        applyImmersiveFlags(activity);
    }

    @SuppressWarnings("deprecation")
    public static void applyImmersiveFlags(Activity activity) {
        View decorView = activity.getWindow().getDecorView();
        decorView.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN);
    }

    @SuppressWarnings("deprecation")
    private static void pulseWakeDisplay(Context context) {
        try {
            PowerManager pm = (PowerManager) context.getSystemService(Context.POWER_SERVICE);
            if (pm == null) return;
            PowerManager.WakeLock wl = pm.newWakeLock(
                    PowerManager.FULL_WAKE_LOCK
                            | PowerManager.ACQUIRE_CAUSES_WAKEUP
                            | PowerManager.ON_AFTER_RELEASE,
                    "opentouchbar:wake");
            wl.acquire(WAKE_PULSE_MS);
        } catch (RuntimeException ignored) {
        }
    }
}
