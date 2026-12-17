package com.phoenixdeck.client.ui;

/**
 * Pure geometry math mapping vertical touch coordinates to 0..100 slider values.
 */
public final class VerticalSliderMath {

    private VerticalSliderMath() {}

    public static int yToPercent(float y, float height, float padVertical) {
        float usable = Math.max(1f, height - 2f * padVertical);
        float clampedY = Math.max(padVertical, Math.min(y, height - padVertical));
        float ratio = 1f - ((clampedY - padVertical) / usable);
        return Math.max(0, Math.min(100, Math.round(ratio * 100f)));
    }

    public static float percentToThumbY(int pct, float height, float padVertical) {
        int clamped = Math.max(0, Math.min(100, pct));
        float usable = Math.max(1f, height - 2f * padVertical);
        return padVertical + usable * (1f - (clamped / 100f));
    }
}
