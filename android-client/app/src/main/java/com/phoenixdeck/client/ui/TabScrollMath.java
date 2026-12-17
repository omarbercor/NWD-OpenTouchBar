package com.phoenixdeck.client.ui;

/**
 * Pure horizontal scroll math for keeping the active window tab fully visible
 * with a small adjacent-tab peek margin so overflow remains discoverable.
 */
public final class TabScrollMath {

    private TabScrollMath() {
    }

    /** Computes the horizontal scroll offset needed to show the active tab and adjacent peek. */
    public static int computeTargetScrollX(
            int currentScrollX,
            int viewportWidth,
            int contentWidth,
            int activeLeft,
            int activeRight,
            int peekPx) {
        if (viewportWidth <= 0 || contentWidth <= viewportWidth) {
            return 0;
        }
        int maxScroll = contentWidth - viewportWidth;
        int clampedCurrent = clamp(currentScrollX, 0, maxScroll);
        int safePeek = Math.max(0, peekPx);
        int tabWidth = Math.max(0, activeRight - activeLeft);
        int effectivePeek = (tabWidth + (2 * safePeek) > viewportWidth)
                ? Math.max(0, (viewportWidth - tabWidth) / 2)
                : safePeek;

        int minDesiredLeft = activeLeft - effectivePeek;
        int maxDesiredRight = activeRight + effectivePeek;
        int target = clampedCurrent;
        if (minDesiredLeft < clampedCurrent) {
            target = minDesiredLeft;
        } else if (maxDesiredRight > clampedCurrent + viewportWidth) {
            target = maxDesiredRight - viewportWidth;
        }
        return clamp(target, 0, maxScroll);
    }

    private static int clamp(int value, int min, int max) {
        return Math.max(min, Math.min(max, value));
    }
}
