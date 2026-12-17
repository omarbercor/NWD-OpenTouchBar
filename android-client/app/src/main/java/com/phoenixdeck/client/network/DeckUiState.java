package com.phoenixdeck.client.network;

import com.phoenixdeck.client.model.ItemStateModel;
import com.phoenixdeck.client.model.MediaStateModel;
import com.phoenixdeck.client.model.OpenWindowModel;
import com.phoenixdeck.client.model.PowerStateModel;
import com.phoenixdeck.client.model.ProfileModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.model.TelemetrySnapshot;

import java.util.Collections;
import java.util.List;
import java.util.Map;

/**
 * Immutable connection and UI state snapshot rendered by UI zone components.
 */
public final class DeckUiState {

    public enum Status { NEEDS_TOKEN, CONNECTING, CONNECTED, AUTH_ERROR }

    public final Status status;
    public final String statusDetail;
    public final String profileId;
    public final String profileName;
    public final String activeExe;
    public final String windowTitle;
    public final ProfileModel activeProfile;
    public final SystemAudioModel audioState;
    public final List<OpenWindowModel> openWindows;
    public final Map<String, ItemStateModel> itemStates;
    public final TelemetrySnapshot telemetry;
    public final MediaStateModel mediaState;
    public final PowerStateModel powerState;
    public final int assetRevision;

    public DeckUiState(
            Status status, String statusDetail, String profileId, String profileName,
            String activeExe, String windowTitle, ProfileModel activeProfile,
            SystemAudioModel audioState, List<OpenWindowModel> openWindows,
            Map<String, ItemStateModel> itemStates, TelemetrySnapshot telemetry,
            MediaStateModel mediaState, PowerStateModel powerState, int assetRevision) {
        this.status = status; this.statusDetail = statusDetail;
        this.profileId = profileId; this.profileName = profileName;
        this.activeExe = activeExe; this.windowTitle = windowTitle;
        this.activeProfile = activeProfile; this.audioState = audioState;
        this.openWindows = Collections.unmodifiableList(openWindows);
        this.itemStates = Collections.unmodifiableMap(itemStates);
        this.telemetry = telemetry; this.mediaState = mediaState;
        this.powerState = powerState != null ? powerState : PowerStateModel.ACTIVE;
        this.assetRevision = assetRevision;
    }

    public static DeckUiState initial() {
        return new DeckUiState(
                Status.NEEDS_TOKEN, "Waiting for token", "default", "Windows Controls", "", "",
                null, new SystemAudioModel(50, false, false), Collections.emptyList(),
                Collections.emptyMap(),
                new TelemetrySnapshot(null, null, null, null, "normal", "normal", "normal", "normal"),
                new MediaStateModel("", "", false), PowerStateModel.ACTIVE, 0);
    }

    public DeckUiState withStatus(Status s, String d, int r) {
        return new DeckUiState(s, d, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, openWindows, itemStates, telemetry, mediaState, powerState, r);
    }
    public DeckUiState withAudio(SystemAudioModel a, int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, a, openWindows, itemStates, telemetry, mediaState, powerState, r);
    }
    public DeckUiState withWindows(List<OpenWindowModel> w, int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, w, itemStates, telemetry, mediaState, powerState, r);
    }
    public DeckUiState withItemStates(Map<String, ItemStateModel> s, int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, openWindows, s, telemetry, mediaState, powerState, r);
    }
    public DeckUiState withTelemetry(TelemetrySnapshot t, int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, openWindows, itemStates, t, mediaState, powerState, r);
    }
    public DeckUiState withMediaState(MediaStateModel m, int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, openWindows, itemStates, telemetry, m, powerState, r);
    }
    public DeckUiState withPowerState(PowerStateModel ps, int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, openWindows, itemStates, telemetry, mediaState, ps, r);
    }
    public DeckUiState withAssetRevision(int r) {
        return new DeckUiState(status, statusDetail, profileId, profileName, activeExe, windowTitle, activeProfile, audioState, openWindows, itemStates, telemetry, mediaState, powerState, r);
    }
    public DeckUiState withActiveProfile(String name, ProfileModel p, int r) {
        return new DeckUiState(status, statusDetail, profileId, name, activeExe, windowTitle, p, audioState, openWindows, itemStates, telemetry, mediaState, powerState, r);
    }
    public DeckUiState withSwitchedProfile(
            String id, String name, String exe, String title, ProfileModel p, int r) {
        return new DeckUiState(Status.CONNECTED, "Connected", id, name, exe, title, p, audioState, openWindows, itemStates, telemetry, mediaState, powerState, r);
    }
}
