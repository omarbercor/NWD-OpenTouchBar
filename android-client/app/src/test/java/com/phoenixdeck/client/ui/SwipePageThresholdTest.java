package com.phoenixdeck.client.ui;

import static org.junit.Assert.assertEquals;

import org.junit.Test;

public class SwipePageThresholdTest {

    @Test
    public void requiresAtLeastOneAndAHalfButtonWidthToSwitchPage() {
        // 900px total with 4 cols and 12px gap -> 3 gaps = 36px -> buttonWidth = 864/4 = 216px -> 1.5x = 324px
        assertEquals(324f, SwipePageFrameLayout.requiredSwipePx(900, 4, 12), 0.01f);
        assertEquals(0f, SwipePageFrameLayout.requiredSwipePx(0, 4, 12), 0.01f);
        assertEquals(450f, SwipePageFrameLayout.requiredSwipePx(300, 0, 0), 0.01f);
    }
}
