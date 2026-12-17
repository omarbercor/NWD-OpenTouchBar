package com.phoenixdeck.client.model;

import org.junit.Test;

import static org.junit.Assert.assertEquals;

public final class DeckGridMathTest {

    @Test
    public void computesSingleCellAndFullRowSliderBounds() {
        // 1000x600 area, 3 rows x 4 cols, 12px gap
        // cellW = (1000 - 36) / 4 = 241, cellH = (600 - 24) / 3 = 192
        DeckGridMath.CellRect topLeft = DeckGridMath.computeCellRect(
                1000, 600, 3, 4, 12, 0, 0, 1, 1);
        assertEquals(0, topLeft.left);
        assertEquals(0, topLeft.top);
        assertEquals(241, topLeft.width);
        assertEquals(192, topLeft.height);

        DeckGridMath.CellRect fullWidthSlider = DeckGridMath.computeCellRect(
                1000, 600, 3, 4, 12, 2, 0, 1, 4);
        assertEquals(0, fullWidthSlider.left);
        assertEquals(408, fullWidthSlider.top);
        assertEquals(1000, fullWidthSlider.width);
        assertEquals(192, fullWidthSlider.height);
    }

    @Test
    public void clampsOutOfRangeSpansSafely() {
        DeckGridMath.CellRect rect = DeckGridMath.computeCellRect(
                800, 400, 2, 4, 10, 1, 2, 3, 5);
        assertEquals(2, (rect.width > 0 && rect.height > 0) ? 2 : 0);
        // Starts at col 2 of 4 -> clamped colSpan = 2
        assertEquals(395, rect.width);
        assertEquals(195, rect.height);
    }
}
