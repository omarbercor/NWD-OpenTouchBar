package com.phoenixdeck.client.model;

/**
 * Optional live telemetry snapshot rendered in the bottom status bar.
 */
public final class TelemetrySnapshot {
    public final Integer cpuPct;
    public final Integer ramPct;
    public final Integer gpuTempC;
    public final Integer gpuPct;
    public final String cpuLevel;
    public final String ramLevel;
    public final String gpuTempLevel;
    public final String gpuLevel;

    public TelemetrySnapshot(
            Integer cpuPct,
            Integer ramPct,
            Integer gpuTempC,
            Integer gpuPct,
            String cpuLevel,
            String ramLevel,
            String gpuTempLevel,
            String gpuLevel) {
        this.cpuPct = cpuPct;
        this.ramPct = ramPct;
        this.gpuTempC = gpuTempC;
        this.gpuPct = gpuPct;
        this.cpuLevel = cpuLevel != null ? cpuLevel : "normal";
        this.ramLevel = ramLevel != null ? ramLevel : "normal";
        this.gpuTempLevel = gpuTempLevel != null ? gpuTempLevel : "normal";
        this.gpuLevel = gpuLevel != null ? gpuLevel : "normal";
    }
}
