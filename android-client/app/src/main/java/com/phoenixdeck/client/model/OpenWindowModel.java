package com.phoenixdeck.client.model;

/**
 * Visible Windows top-level window shown in the top switcher bar.
 */
public final class OpenWindowModel {
    public final long hwnd;
    public final String exeName;
    public final String title;
    public final boolean isActive;
    public final String iconAsset;
    public final String iconHash;
    public final boolean hasAudio;
    public final boolean audioMuted;

    public OpenWindowModel(
            long hwnd,
            String exeName,
            String title,
            boolean isActive,
            String iconAsset,
            String iconHash,
            boolean hasAudio,
            boolean audioMuted) {
        this.hwnd = hwnd;
        this.exeName = exeName;
        this.title = title;
        this.isActive = isActive;
        this.iconAsset = iconAsset != null ? iconAsset : "";
        this.iconHash = iconHash != null ? iconHash : "";
        this.hasAudio = hasAudio;
        this.audioMuted = audioMuted;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof OpenWindowModel)) return false;
        OpenWindowModel other = (OpenWindowModel) o;
        return hwnd == other.hwnd
                && isActive == other.isActive
                && hasAudio == other.hasAudio
                && audioMuted == other.audioMuted
                && exeName.equals(other.exeName)
                && title.equals(other.title)
                && iconAsset.equals(other.iconAsset)
                && iconHash.equals(other.iconHash);
    }

    @Override
    public int hashCode() {
        int res = Long.valueOf(hwnd).hashCode();
        res = 31 * res + exeName.hashCode();
        res = 31 * res + title.hashCode();
        res = 31 * res + (isActive ? 1 : 0);
        res = 31 * res + iconAsset.hashCode();
        res = 31 * res + iconHash.hashCode();
        res = 31 * res + (hasAudio ? 1 : 0);
        res = 31 * res + (audioMuted ? 1 : 0);
        return res;
    }
}
