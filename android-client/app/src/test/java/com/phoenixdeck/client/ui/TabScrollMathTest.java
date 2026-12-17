package com.phoenixdeck.client.ui;

import static org.junit.Assert.assertEquals;

import org.junit.Test;

public final class TabScrollMathTest {

    @Test
    public void noScrollWhenContentFitsViewport() {
        assertEquals(0, TabScrollMath.computeTargetScrollX(50, 1000, 800, 100, 300, 40));
    }

    @Test
    public void rightClippedTabScrollsWithPeekOfNextTab() {
        int target = TabScrollMath.computeTargetScrollX(0, 1000, 1600, 900, 1120, 40);
        assertEquals(160, target);
    }

    @Test
    public void lastTabClampsToMaxScroll() {
        int target = TabScrollMath.computeTargetScrollX(0, 1000, 1400, 1200, 1400, 40);
        assertEquals(400, target);
    }

    @Test
    public void leftClippedTabScrollsWithPeekOfPreviousTab() {
        int target = TabScrollMath.computeTargetScrollX(500, 1000, 1600, 350, 520, 40);
        assertEquals(310, target);
    }

    @Test
    public void firstTabClampsToZero() {
        int target = TabScrollMath.computeTargetScrollX(300, 1000, 1600, 0, 180, 40);
        assertEquals(0, target);
    }

    @Test
    public void alreadyVisibleTabWithinPeekDoesNotMove() {
        int target = TabScrollMath.computeTargetScrollX(200, 1000, 1600, 300, 500, 40);
        assertEquals(200, target);
    }

    @Test
    public void wideTabShrinksPeekSoFullTabStaysVisible() {
        int target = TabScrollMath.computeTargetScrollX(0, 300, 1200, 400, 680, 40);
        assertEquals(390, target);
    }
}
