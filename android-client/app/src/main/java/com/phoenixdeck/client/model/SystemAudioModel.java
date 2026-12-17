package com.phoenixdeck.client.model;

/**
 * Live Windows system audio state mirrored from daemon.
 */
public final class SystemAudioModel {
    public final int masterVolumePct;
    public final boolean masterMuted;
    public final boolean micMuted;

    public SystemAudioModel(int masterVolumePct, boolean masterMuted, boolean micMuted) {
        this.masterVolumePct = masterVolumePct;
        this.masterMuted = masterMuted;
        this.micMuted = micMuted;
    }
}
