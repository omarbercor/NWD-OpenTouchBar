package com.phoenixdeck.client.ui;

import com.phoenixdeck.client.model.MediaStateModel;
import com.phoenixdeck.client.network.DeckUiState.Status;
import com.phoenixdeck.client.ui.TelemetryLevelStyle.Severity;

import org.junit.Test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

public class TelemetryLevelStyleTest {

    @Test
    public void parsesSeverityLevelsWithCalmDefault() {
        assertEquals(Severity.NORMAL, TelemetryLevelStyle.parseSeverity(null));
        assertEquals(Severity.NORMAL, TelemetryLevelStyle.parseSeverity(""));
        assertEquals(Severity.NORMAL, TelemetryLevelStyle.parseSeverity("normal"));
        assertEquals(Severity.WARN, TelemetryLevelStyle.parseSeverity("warn"));
        assertEquals(Severity.WARN, TelemetryLevelStyle.parseSeverity("WARN"));
        assertEquals(Severity.DANGER, TelemetryLevelStyle.parseSeverity("danger"));
        assertEquals(Severity.DANGER, TelemetryLevelStyle.parseSeverity("DANGER"));
    }

    @Test
    public void connectedStatusUsesCalmGrayNeverGreenAndAlertsOnlyWhenNeeded() {
        assertEquals("#52525B", TelemetryLevelStyle.statusLedHex(Status.CONNECTED));
        assertFalse(TelemetryLevelStyle.statusNeedsAttention(Status.CONNECTED));

        assertEquals("#F59E0B", TelemetryLevelStyle.statusLedHex(Status.CONNECTING));
        assertTrue(TelemetryLevelStyle.statusNeedsAttention(Status.CONNECTING));

        assertEquals("#EF4444", TelemetryLevelStyle.statusLedHex(Status.AUTH_ERROR));
        assertTrue(TelemetryLevelStyle.statusNeedsAttention(Status.AUTH_ERROR));

        assertEquals("#EF4444", TelemetryLevelStyle.statusLedHex(Status.NEEDS_TOKEN));
        assertTrue(TelemetryLevelStyle.statusNeedsAttention(Status.NEEDS_TOKEN));

        assertEquals("link", TelemetryLevelStyle.statusIconKey(Status.CONNECTED));
        assertEquals("unlink", TelemetryLevelStyle.statusIconKey(Status.CONNECTING));
        assertEquals("unlink", TelemetryLevelStyle.statusIconKey(Status.AUTH_ERROR));
    }

    @Test
    public void tightMetricsAttachValuesNextToLabels() {
        assertEquals("CPU 100%", TelemetryLevelStyle.formatPercentMetric("CPU", 100));
        assertEquals("CPU 99%", TelemetryLevelStyle.formatPercentMetric("CPU", 99));
        assertEquals("CPU 8%", TelemetryLevelStyle.formatPercentMetric("CPU", 8));
        assertEquals("CPU --%", TelemetryLevelStyle.formatPercentMetric("CPU", null));

        assertEquals("GPU 100°C", TelemetryLevelStyle.formatTempMetric("GPU", 100));
        assertEquals("GPU 48°C", TelemetryLevelStyle.formatTempMetric("GPU", 48));
        assertEquals("GPU --°C", TelemetryLevelStyle.formatTempMetric("GPU", null));
    }

    @Test
    public void mediaMarqueeFormatsPlainTitleAndSelectsLucideIcon() {
        assertEquals("", TelemetryLevelStyle.formatMediaMarquee(null));
        assertEquals("", TelemetryLevelStyle.formatMediaMarquee(new MediaStateModel("", "Artist", true)));
        MediaStateModel playing = new MediaStateModel("Age of Empires IV", "Official Channel", true);
        MediaStateModel paused = new MediaStateModel("Age of Empires IV - Soundtrack", "Soundtrack", false);
        assertEquals("Age of Empires IV \u2014 Official Channel", TelemetryLevelStyle.formatMediaMarquee(playing));
        assertEquals("Age of Empires IV - Soundtrack", TelemetryLevelStyle.formatMediaMarquee(paused));
        assertEquals("play", TelemetryLevelStyle.mediaIconKey(playing));
        assertEquals("pause", TelemetryLevelStyle.mediaIconKey(paused));
    }
}
