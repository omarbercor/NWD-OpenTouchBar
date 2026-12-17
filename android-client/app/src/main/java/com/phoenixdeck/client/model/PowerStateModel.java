package com.phoenixdeck.client.model;

/**
 * Immutable snapshot of the Windows host session, power transition, and idle states.
 */
public final class PowerStateModel {

    public static final PowerStateModel ACTIVE = new PowerStateModel("active", "");
    public static final PowerStateModel OFFLINE_BLACKOUT = new PowerStateModel("shutdown", "blackout");

    public final String state;
    public final String idleMode;

    public PowerStateModel(String state, String idleMode) {
        this.state = state != null ? state : "active";
        this.idleMode = idleMode != null ? idleMode : "";
    }

    public boolean isBlackout() {
        return "display_off".equals(state) || "blackout".equals(idleMode);
    }

    public boolean isTransition() {
        if ("blackout".equals(idleMode)) {
            return false;
        }
        return "restarting".equals(state)
                || "shutting_down".equals(state)
                || "shutdown".equals(state)
                || "suspending".equals(state)
                || "suspended".equals(state)
                || "hibernating".equals(state);
    }

    public long transitionDurationMs() {
        if ("restarting".equals(state)) {
            return 60_000L;
        }
        if ("shutting_down".equals(state)) {
            return 7_000L;
        }
        if ("shutdown".equals(state)) {
            return 8_000L;
        }
        if ("suspending".equals(state) || "suspended".equals(state) || "hibernating".equals(state)) {
            return 5_000L;
        }
        return 0L;
    }

    public boolean isLocked() {
        return "locked".equals(state);
    }

    public boolean isActive() {
        return !isBlackout() && !isLocked() && !isTransition();
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof PowerStateModel)) return false;
        PowerStateModel that = (PowerStateModel) o;
        return state.equals(that.state) && idleMode.equals(that.idleMode);
    }

    @Override
    public int hashCode() {
        return 31 * state.hashCode() + idleMode.hashCode();
    }
}
