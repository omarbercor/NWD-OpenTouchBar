package com.phoenixdeck.client.model;

import org.junit.Test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

public class PowerStateModelTest {

    @Test
    public void activeStateFlags() {
        PowerStateModel active = PowerStateModel.ACTIVE;
        assertTrue(active.isActive());
        assertFalse(active.isLocked());
        assertFalse(active.isBlackout());
        assertFalse(active.isTransition());
    }

    @Test
    public void lockedStateFlags() {
        PowerStateModel locked = new PowerStateModel("locked", "wallpaper_lock");
        assertTrue(locked.isLocked());
        assertFalse(locked.isBlackout());
        assertFalse(locked.isTransition());
        assertFalse(locked.isActive());
    }

    @Test
    public void displayOffAndOfflineAreImmediateBlackout() {
        PowerStateModel displayOff = new PowerStateModel("display_off", "blackout");
        assertTrue(displayOff.isBlackout());
        assertFalse(displayOff.isTransition());
        assertTrue(PowerStateModel.OFFLINE_BLACKOUT.isBlackout());
        assertFalse(PowerStateModel.OFFLINE_BLACKOUT.isTransition());
    }

    @Test
    public void powerTransitionsAndDurationsMatchSpec() {
        PowerStateModel restarting = new PowerStateModel("restarting", "restarting");
        PowerStateModel shuttingDown = new PowerStateModel("shutting_down", "shutting_down");
        PowerStateModel osShutdown = new PowerStateModel("shutdown", "shutdown");
        PowerStateModel suspending = new PowerStateModel("suspending", "suspending");
        PowerStateModel osSuspended = new PowerStateModel("suspended", "suspending");
        PowerStateModel hibernating = new PowerStateModel("hibernating", "hibernating");

        for (PowerStateModel ps : new PowerStateModel[]{
                restarting, shuttingDown, osShutdown, suspending, osSuspended, hibernating
        }) {
            assertTrue(ps.isTransition());
            assertFalse(ps.isBlackout());
            assertFalse(ps.isLocked());
            assertFalse(ps.isActive());
        }

        assertEquals(60_000L, restarting.transitionDurationMs());
        assertEquals(7_000L, shuttingDown.transitionDurationMs());
        assertEquals(8_000L, osShutdown.transitionDurationMs());
        assertEquals(5_000L, suspending.transitionDurationMs());
        assertEquals(5_000L, osSuspended.transitionDurationMs());
        assertEquals(5_000L, hibernating.transitionDurationMs());
    }
}
