package com.phoenixdeck.client.model;

import org.json.JSONObject;

import java.util.Collections;
import java.util.List;

/**
 * Immutable deck profile model decoupled from Android Views.
 */
public final class ProfileModel {

    public final String id;
    public final String name;
    public final int rows;
    public final int cols;
    public final int gapPx;
    public final boolean sidebarVisible;
    public final List<DeckItemModel> sidebarItems;
    public final String backgroundMode;
    public final String backgroundColor;
    public final String backgroundAsset;
    public final float overlayOpacity;
    public final String accentColor;
    public final String cornerShape;
    public final String fontStyle;
    public final List<DeckItemModel> items;

    public ProfileModel(
            String id,
            String name,
            int rows,
            int cols,
            int gapPx,
            boolean sidebarVisible,
            List<DeckItemModel> sidebarItems,
            String backgroundMode,
            String backgroundColor,
            String backgroundAsset,
            float overlayOpacity,
            String accentColor,
            String cornerShape,
            String fontStyle,
            List<DeckItemModel> items) {
        this.id = id;
        this.name = name;
        this.rows = rows;
        this.cols = cols;
        this.gapPx = gapPx;
        this.sidebarVisible = sidebarVisible;
        this.sidebarItems = Collections.unmodifiableList(sidebarItems);
        this.backgroundMode = backgroundMode;
        this.backgroundColor = backgroundColor;
        this.backgroundAsset = backgroundAsset;
        this.overlayOpacity = overlayOpacity;
        this.accentColor = accentColor;
        this.cornerShape = cornerShape;
        this.fontStyle = fontStyle;
        this.items = Collections.unmodifiableList(items);
    }

    public static ProfileModel fromJson(JSONObject json) {
        return ProfileJsonParser.fromJson(json);
    }
}
