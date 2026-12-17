package com.phoenixdeck.client.ui.input;

import org.junit.Test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

/**
 * Unit tests for pointer acceleration, fractional remainder retention, and two-finger scroll math.
 */
public final class TouchpadMathTest {

    @Test
    public void scaleMovePreservesSubPixelRemainders() {
        float[] rem = new float[2];
        int[] first = TouchpadMath.scaleMove(0.2f, 0.2f, 2.0f, rem);
        int[] second = TouchpadMath.scaleMove(0.2f, 0.2f, 2.0f, rem);
        int[] third = TouchpadMath.scaleMove(0.4f, 0.4f, 2.0f, rem);
        int totalX = first[0] + second[0] + third[0];
        int totalY = first[1] + second[1] + third[1];
        assertTrue(totalX >= 1);
        assertEquals(totalX, totalY);
    }

    @Test
    public void scaleMoveAppliesNonLinearAccelerationOnFastSwipes() {
        int[] slow = TouchpadMath.scaleMove(4f, 0f, 1.0f, new float[2]);
        int[] fast = TouchpadMath.scaleMove(40f, 0f, 1.0f, new float[2]);
        assertTrue(slow[0] > 0);
        assertTrue(fast[0] > slow[0] * 12);
    }

    @Test
    public void scaleScrollUsesNaturalPrecisionSignAndDirection() {
        int[] scrollUpGesture = TouchpadMath.scaleScroll(0f, -20f, 1.0f, new float[2]);
        assertEquals(0, scrollUpGesture[0]);
        assertTrue(scrollUpGesture[1] < 0);

        int[] scrollLeftGesture = TouchpadMath.scaleScroll(-20f, 0f, 1.0f, new float[2]);
        assertTrue(scrollLeftGesture[0] > 0);
        assertEquals(0, scrollLeftGesture[1]);
    }
}
