package com.phoenixdeck.client.ui.input;

/**
 * Pure density-independent pointer acceleration and two-finger scroll math for the Touchpad.
 */
public final class TouchpadMath {

    public static final float TAP_SLOP_DP = 10f;
    public static final float TWO_FINGER_TAP_SLOP_DP = 14f;
    public static final long TAP_MAX_MS = 240L;
    public static final long TWO_FINGER_TAP_MAX_MS = 260L;
    public static final long DOUBLE_TAP_WINDOW_MS = 260L;

    private static final float MOVE_BASE_GAIN = 1.65f;
    private static final float MOVE_ACCEL_SLOPE = 0.055f;
    private static final float MOVE_MAX_ACCEL = 3.2f;
    private static final float SCROLL_WHEEL_PER_DP = 4.5f;

    private TouchpadMath() {}

    /**
     * Converts pixel pointer deltas into accelerated Win32 pixel deltas, preserving fractional
     * remainders in {@code remainderOut} (length >= 2) across coalescing frames.
     */
    public static int[] scaleMove(float dxPx, float dyPx, float density, float[] remainderOut) {
        float safeDensity = density > 0f ? density : 1f;
        float dxDp = dxPx / safeDensity;
        float dyDp = dyPx / safeDensity;
        float distDp = (float) Math.hypot(dxDp, dyDp);
        float accel = clamp(1.0f + distDp * MOVE_ACCEL_SLOPE, 1.0f, MOVE_MAX_ACCEL);
        float gain = MOVE_BASE_GAIN * accel;

        float totalX = dxDp * gain + (remainderOut != null ? remainderOut[0] : 0f);
        float totalY = dyDp * gain + (remainderOut != null ? remainderOut[1] : 0f);
        int outX = Math.round(totalX);
        int outY = Math.round(totalY);
        if (remainderOut != null) {
            remainderOut[0] = totalX - outX;
            remainderOut[1] = totalY - outY;
        }
        return new int[]{outX, outY};
    }

    /**
     * Converts two-finger pixel drag deltas into Win32 wheel ticks (natural precision scrolling).
     * Negative vertical drag (fingers up) yields negative {@code dy} (scroll down on Windows).
     */
    public static int[] scaleScroll(float dxPx, float dyPx, float density, float[] remainderOut) {
        float safeDensity = density > 0f ? density : 1f;
        float dxDp = dxPx / safeDensity;
        float dyDp = dyPx / safeDensity;

        float totalX = -dxDp * SCROLL_WHEEL_PER_DP + (remainderOut != null ? remainderOut[0] : 0f);
        float totalY = dyDp * SCROLL_WHEEL_PER_DP + (remainderOut != null ? remainderOut[1] : 0f);
        int outX = Math.round(totalX);
        int outY = Math.round(totalY);
        if (remainderOut != null) {
            remainderOut[0] = totalX - outX;
            remainderOut[1] = totalY - outY;
        }
        return new int[]{outX, outY};
    }

    public static float pxToDp(float px, float density) {
        return px / (density > 0f ? density : 1f);
    }

    private static float clamp(float val, float min, float max) {
        return Math.max(min, Math.min(max, val));
    }
}
