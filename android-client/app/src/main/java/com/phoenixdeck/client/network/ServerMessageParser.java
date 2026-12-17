package com.phoenixdeck.client.network;

import com.phoenixdeck.client.model.ItemStateModel;
import com.phoenixdeck.client.model.MediaStateModel;
import com.phoenixdeck.client.model.OpenWindowModel;
import com.phoenixdeck.client.model.PowerStateModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.model.TelemetrySnapshot;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Parses incoming daemon WebSocket state payloads into immutable UI state models.
 */
public final class ServerMessageParser {

    private ServerMessageParser() {}

    public static DeckUiState parseStateUpdate(
            String type, JSONObject msg, DeckUiState current, int assetRevision) {
        if ("SYSTEM_STATE".equals(type)) {
            return current.withAudio(parseSystemAudio(msg, current.audioState), assetRevision);
        }
        if ("OPEN_WINDOWS".equals(type)) {
            return current.withWindows(parseOpenWindows(msg.optJSONArray("windows")), assetRevision);
        }
        if ("ITEM_STATES".equals(type)) {
            return current.withItemStates(parseItemStates(msg.optJSONObject("states")), assetRevision);
        }
        if ("TELEMETRY".equals(type)) {
            TelemetrySnapshot snapshot = parseTelemetry(msg);
            return snapshot != null ? current.withTelemetry(snapshot, assetRevision) : null;
        }
        if ("MEDIA_STATE".equals(type)) {
            return current.withMediaState(parseMediaState(msg), assetRevision);
        }
        if ("POWER_STATE".equals(type)) {
            return current.withPowerState(parsePowerState(msg), assetRevision);
        }
        return null;
    }

    public static Map<String, String> parseManifestHashes(JSONArray arr, String keyField) {
        Map<String, String> result = new LinkedHashMap<>();
        if (arr == null) return result;
        for (int i = 0; i < arr.length(); i++) {
            JSONObject entry = arr.optJSONObject(i);
            if (entry == null) continue;
            String key = entry.optString(keyField, "");
            if (!key.isEmpty()) {
                result.put(key, entry.optString("hash", ""));
            }
        }
        return result;
    }

    public static SystemAudioModel parseSystemAudio(JSONObject msg, SystemAudioModel fallback) {
        return new SystemAudioModel(
                msg.optInt("master_volume_pct", fallback.masterVolumePct),
                msg.optBoolean("master_muted", fallback.masterMuted),
                msg.optBoolean("mic_muted", fallback.micMuted));
    }

    public static List<OpenWindowModel> parseOpenWindows(JSONArray arr) {
        List<OpenWindowModel> list = new ArrayList<>();
        if (arr == null) return list;
        for (int i = 0; i < arr.length(); i++) {
            JSONObject o = arr.optJSONObject(i);
            if (o == null) continue;
            list.add(new OpenWindowModel(
                    o.optLong("hwnd", 0L),
                    o.optString("exe_name", "app.exe"),
                    o.optString("title", ""),
                    o.optBoolean("is_active", false),
                    o.optString("icon_asset", ""),
                    o.optString("icon_hash", ""),
                    o.optBoolean("has_audio", false),
                    o.optBoolean("audio_muted", false)));
        }
        return list;
    }

    public static Map<String, ItemStateModel> parseItemStates(JSONObject statesObj) {
        Map<String, ItemStateModel> map = new HashMap<>();
        if (statesObj == null) return map;
        Iterator<String> keys = statesObj.keys();
        while (keys.hasNext()) {
            String key = keys.next();
            JSONObject obj = statesObj.optJSONObject(key);
            if (obj == null) continue;
            map.put(key, new ItemStateModel(
                    obj.optString("state", "normal"),
                    obj.optString("subtitle", ""),
                    obj.optString("icon_override", "")));
        }
        return map;
    }

    public static TelemetrySnapshot parseTelemetry(JSONObject msg) {
        JSONObject m = msg.optJSONObject("metrics");
        if (m == null) return null;
        JSONObject lv = msg.optJSONObject("levels");
        return new TelemetrySnapshot(
                readRoundedMetric(m, "cpu_percent"),
                readRoundedMetric(m, "ram_percent"),
                readRoundedMetric(m, "gpu_temp_c"),
                readRoundedMetric(m, "gpu_percent"),
                lv != null ? lv.optString("cpu_percent", "normal") : "normal",
                lv != null ? lv.optString("ram_percent", "normal") : "normal",
                lv != null ? lv.optString("gpu_temp_c", "normal") : "normal",
                lv != null ? lv.optString("gpu_percent", "normal") : "normal");
    }

    public static MediaStateModel parseMediaState(JSONObject msg) {
        return new MediaStateModel(
                msg.optString("title", ""),
                msg.optString("artist", ""),
                msg.optBoolean("playing", false));
    }

    public static PowerStateModel parsePowerState(JSONObject msg) {
        String state = msg.optString("state", "active");
        String idleMode = msg.isNull("idle_mode") ? "" : msg.optString("idle_mode", "");
        return new PowerStateModel(state, idleMode);
    }

    public static Integer readRoundedMetric(JSONObject metrics, String key) {
        if (!metrics.has(key) || metrics.isNull(key)) return null;
        return (int) Math.round(metrics.optDouble(key));
    }
}
