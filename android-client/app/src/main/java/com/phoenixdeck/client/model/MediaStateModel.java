package com.phoenixdeck.client.model;

/**
 * Optional Windows SMTC media metadata streamed to the bottom bar marquee.
 */
public final class MediaStateModel {
    public final String title;
    public final String artist;
    public final boolean playing;

    public MediaStateModel(String title, String artist, boolean playing) {
        this.title = title != null ? title.trim() : "";
        this.artist = artist != null ? artist.trim() : "";
        this.playing = playing;
    }
}
