package com.phoenixdeck.client.ui;

import android.content.Context;
import android.os.Build;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.HapticFeedbackConstants;
import android.view.View;

/**
 * Provides crisp tactile haptic feedback on button taps, swipes, and long-press gestures.
 */
public final class Haptics {

    private Haptics() {}

    public static void tap(View view) {
        trigger(view, HapticFeedbackConstants.VIRTUAL_KEY, 16L);
    }

    public static void heavy(View view) {
        trigger(view, HapticFeedbackConstants.LONG_PRESS, 28L);
    }

    @SuppressWarnings("deprecation")
    private static void trigger(View view, int constant, long fallbackMs) {
        if (view == null) return;
        try {
            if (view.performHapticFeedback(constant, HapticFeedbackConstants.FLAG_IGNORE_GLOBAL_SETTING)) {
                return;
            }
            Vibrator vibrator = (Vibrator) view.getContext().getSystemService(Context.VIBRATOR_SERVICE);
            if (vibrator == null || !vibrator.hasVibrator()) return;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                vibrator.vibrate(VibrationEffect.createOneShot(fallbackMs, VibrationEffect.DEFAULT_AMPLITUDE));
            } else {
                vibrator.vibrate(fallbackMs);
            }
        } catch (Throwable ignored) {
            // Haptics should never block touch input on devices lacking a vibrator.
        }
    }
}
