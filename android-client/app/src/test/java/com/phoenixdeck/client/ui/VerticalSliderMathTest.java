package com.phoenixdeck.client.ui;

import org.junit.Test;

import static org.junit.Assert.assertEquals;

public final class VerticalSliderMathTest {

    @Test
    public void mapsTouchYToPercentageAndClampsBounds() {
        // Height 240, vertical pad 20 -> usable 200 [20..220]
        assertEquals(100, VerticalSliderMath.yToPercent(0f, 240f, 20f));
        assertEquals(100, VerticalSliderMath.yToPercent(20f, 240f, 20f));
        assertEquals(50, VerticalSliderMath.yToPercent(120f, 240f, 20f));
        assertEquals(0, VerticalSliderMath.yToPercent(220f, 240f, 20f));
        assertEquals(0, VerticalSliderMath.yToPercent(300f, 240f, 20f));
    }

    @Test
    public void mapsPercentBackToThumbY() {
        assertEquals(20f, VerticalSliderMath.percentToThumbY(100, 240f, 20f), 0.01f);
        assertEquals(120f, VerticalSliderMath.percentToThumbY(50, 240f, 20f), 0.01f);
        assertEquals(220f, VerticalSliderMath.percentToThumbY(0, 240f, 20f), 0.01f);
    }
}
