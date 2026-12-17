package com.phoenixdeck.client.network;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.List;

/**
 * Serializes outbound JSON protocol messages sent to the PhoenixDeck daemon.
 */
public final class OutboundMessageBuilder {

    private OutboundMessageBuilder() {}

    public static String hello(
            int protocolVersion, String token, String deviceId, String deviceModel,
            int androidSdk, int screenWidth, int screenHeight) {
        try {
            return base("HELLO")
                    .put("protocol_version", protocolVersion)
                    .put("token", token)
                    .put("device_id", deviceId)
                    .put("device_model", deviceModel)
                    .put("android_sdk", androidSdk)
                    .put("screen", screenWidth + "x" + screenHeight)
                    .toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String requestProfile(String profileId) {
        try {
            return base("REQUEST_PROFILE").put("profile_id", profileId).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String triggerAction(String profileId, String itemId) {
        try {
            return base("TRIGGER_ACTION")
                    .put("profile_id", profileId).put("item_id", itemId).put("event", "tap").toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String setValue(String profileId, String itemId, int value) {
        try {
            return base("SET_VALUE")
                    .put("profile_id", profileId).put("item_id", itemId).put("value", value).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String focusWindow(long hwnd) {
        try {
            return base("FOCUS_WINDOW").put("hwnd", hwnd).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String closeWindow(long hwnd) {
        try {
            return base("CLOSE_WINDOW").put("hwnd", hwnd).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String toggleAppMute(String exeName) {
        try {
            return base("TOGGLE_APP_MUTE").put("exe_name", exeName).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String mouseMove(int dx, int dy) {
        try {
            return base("MOUSE_MOVE").put("dx", dx).put("dy", dy).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String mouseButton(String button, String event) {
        try {
            return base("MOUSE_BUTTON").put("button", button).put("event", event).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String mouseScroll(int dx, int dy) {
        try {
            return base("MOUSE_SCROLL").put("dx", dx).put("dy", dy).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String textInput(String text) {
        try {
            return base("TEXT_INPUT").put("text", text).toString();
        } catch (JSONException e) {
            return null;
        }
    }

    public static String keyInput(String key, List<String> modifiers) {
        try {
            JSONObject obj = base("KEY_INPUT").put("key", key);
            if (modifiers != null && !modifiers.isEmpty()) {
                JSONArray arr = new JSONArray();
                for (String m : modifiers) arr.put(m);
                obj.put("modifiers", arr);
            }
            return obj.toString();
        } catch (JSONException e) {
            return null;
        }
    }

    private static JSONObject base(String type) throws JSONException {
        return new JSONObject().put("type", type);
    }
}
