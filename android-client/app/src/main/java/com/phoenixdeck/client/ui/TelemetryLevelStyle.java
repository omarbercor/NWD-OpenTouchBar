package com.phoenixdeck.client.ui;

import com.phoenixdeck.client.model.MediaStateModel;
import com.phoenixdeck.client.network.DeckUiState.Status;

import java.util.Locale;

/**
 * Calm-tech severity, connection indicator, and fixed-width bottom-bar formatting helpers.
 */
public final class TelemetryLevelStyle {

    public enum Severity {
        NORMAL,
        WARN,
        DANGER
    }

    public static final String LED_CALM_CONNECTED_HEX = "#52525B";
    public static final String LED_WARN_HEX = "#F59E0B";
    public static final String LED_DANGER_HEX = "#EF4444";

    private TelemetryLevelStyle() {
    }

    public static Severity parseSeverity(String raw) {
        if ("danger".equalsIgnoreCase(raw)) {
            return Severity.DANGER;
        }
        if ("warn".equalsIgnoreCase(raw)) {
            return Severity.WARN;
        }
        return Severity.NORMAL;
    }

    public static String statusLedHex(Status status) {
        if (status == Status.CONNECTED) {
            return LED_CALM_CONNECTED_HEX;
        }
        if (status == Status.AUTH_ERROR || status == Status.NEEDS_TOKEN) {
            return LED_DANGER_HEX;
        }
        return LED_WARN_HEX;
    }

    public static boolean statusNeedsAttention(Status status) {
        return status != Status.CONNECTED;
    }

    public static String statusIconKey(Status status) {
        return status == Status.CONNECTED ? "link" : "unlink";
    }

    /** Formats e.g. {@code "CPU 100%"}, {@code "CPU 99%"}, or {@code "CPU --%"} tightly next to its label. */
    public static String formatPercentMetric(String label, Integer value) {
        if (value == null) {
            return label + " --%";
        }
        return label + " " + value + "%";
    }

    /** Formats e.g. {@code "GPU 100°C"}, {@code "GPU 48°C"}, or {@code "GPU --°C"} tightly next to its label. */
    public static String formatTempMetric(String label, Integer value) {
        if (value == null) {
            return label + " --°C";
        }
        return label + " " + value + "°C";
    }

    /** Returns plain SMTC title (+ artist) without Unicode icon glyphs, or empty string when idle. */
    public static String formatMediaMarquee(MediaStateModel media) {
        if (media == null || media.title.isEmpty()) {
            return "";
        }
        if (!media.artist.isEmpty()
                && !media.title.toLowerCase(Locale.US).contains(media.artist.toLowerCase(Locale.US))) {
            return media.title + " \u2014 " + media.artist;
        }
        return media.title;
    }

    public static String mediaIconKey(MediaStateModel media) {
        return (media != null && media.playing) ? "play" : "pause";
    }
}
