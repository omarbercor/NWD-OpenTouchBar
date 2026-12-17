package com.phoenixdeck.client.model;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.List;

/**
 * Parses daemon profile JSON payloads into {@link ProfileModel} instances.
 */
public final class ProfileJsonParser {

    private ProfileJsonParser() {}

    public static ProfileModel fromJson(JSONObject json) {
        String id = json.optString("id", "default");
        String name = json.optString("name", id);

        JSONObject grid = json.optJSONObject("grid");
        int rows = grid != null ? Math.max(1, grid.optInt("rows", 2)) : 2;
        int cols = grid != null ? Math.max(1, grid.optInt("cols", 4)) : 4;
        int gapPx = grid != null ? Math.max(0, grid.optInt("gap_px", 12)) : 12;

        JSONObject sidebar = json.optJSONObject("sidebar");
        boolean sidebarVisible = sidebar == null || sidebar.optBoolean("visible", true);
        List<DeckItemModel> sidebarItems = parseItems(sidebar != null ? sidebar.optJSONArray("items") : null);

        JSONObject theme = json.optJSONObject("theme");
        String backgroundMode = theme != null ? theme.optString("background_mode", "desktop_wallpaper") : "desktop_wallpaper";
        String backgroundColor = theme != null ? theme.optString("background_color", "#111214") : "#111214";
        String backgroundAsset = (theme != null && !theme.isNull("background_asset"))
                ? theme.optString("background_asset", "")
                : "";
        float overlayOpacity = theme != null ? (float) theme.optDouble("overlay_opacity", 0.55) : 0.55f;
        overlayOpacity = Math.max(0f, Math.min(0.95f, overlayOpacity));
        String accent = theme != null ? theme.optString("accent_color", "#FF5A1F") : "#FF5A1F";
        String cornerShape = theme != null ? theme.optString("corner_shape", "squircle") : "squircle";
        String fontStyle = theme != null ? theme.optString("font_style", "monospace") : "monospace";

        List<DeckItemModel> items = parseItems(json.optJSONArray("items"));
        return new ProfileModel(
                id,
                name,
                rows,
                cols,
                gapPx,
                sidebarVisible,
                sidebarItems,
                backgroundMode,
                backgroundColor,
                backgroundAsset,
                overlayOpacity,
                accent,
                cornerShape,
                fontStyle,
                items);
    }

    private static List<DeckItemModel> parseItems(JSONArray arr) {
        List<DeckItemModel> items = new ArrayList<>();
        if (arr == null) {
            return items;
        }
        for (int i = 0; i < arr.length(); i++) {
            JSONObject obj = arr.optJSONObject(i);
            if (obj == null) {
                continue;
            }
            JSONObject action = obj.optJSONObject("action");
            String actionKind = action != null ? action.optString("kind", "") : "";
            String audioTarget = action != null ? action.optString("target", "") : "";
            String audioOp = action != null ? action.optString("operation", "") : "";

            String iconName = "";
            String iconActiveName = "";
            String iconAsset = "";
            boolean showLabel = true;
            Object rawIcon = obj.opt("icon");
            if (rawIcon instanceof JSONObject) {
                JSONObject iconObj = (JSONObject) rawIcon;
                iconName = !iconObj.isNull("name") ? iconObj.optString("name", "") : "";
                iconActiveName = !iconObj.isNull("active_name") ? iconObj.optString("active_name", "") : "";
                iconAsset = !iconObj.isNull("asset") ? iconObj.optString("asset", "") : "";
                showLabel = iconObj.optBoolean("show_label", true);
            } else if (rawIcon instanceof String) {
                iconAsset = (String) rawIcon;
            }

            items.add(new DeckItemModel(
                    obj.optString("id", "item_" + i),
                    Math.max(0, obj.optInt("page", 0)),
                    obj.optInt("row", 0),
                    obj.optInt("col", 0),
                    Math.max(1, obj.optInt("row_span", 1)),
                    Math.max(1, obj.optInt("col_span", 1)),
                    obj.optString("type", "button"),
                    obj.optString("label", obj.optString("id", "ITEM")),
                    iconName,
                    iconActiveName,
                    iconAsset,
                    showLabel,
                    actionKind,
                    audioTarget,
                    audioOp,
                    obj.optString("control", ""),
                    obj.optInt("min", 0),
                    obj.optInt("max", 100)));
        }
        return items;
    }
}
