package com.phoenixdeck.client.ui.theme;

import android.graphics.Color;

import com.phoenixdeck.client.model.ProfileModel;

/**
 * Standardized UX/UI design tokens (8dp spatial grid, 48dp minimum touch targets, 24dp icons).
 * Future community Theme Packs override these variables without changing view logic.
 */
public final class ThemeTokens {

    public static final String DEFAULT_TAB_ACCENT_HEX = "#FF5A1F";

    public final int surfaceColor;
    public final int surfacePressedColor;
    public final int subtleActiveSurfaceColor;
    public final int activeSurfaceColor;
    public final int tabActiveSurfaceColor;
    public final int barSurfaceColor;
    public final int borderColor;
    public final int accentColor;
    public final int dangerFillColor;
    public final int dangerBorderColor;
    public final int textPrimaryColor;
    public final int activeTextColor;
    public final int tabActiveTextColor;
    public final int textMutedColor;
    public final int warningColor = Color.parseColor("#F59E0B");
    public final String cornerShape;

    // 8dp spatial scale
    public final float spaceXsDp = 4f;
    public final float spaceSmDp = 8f;
    public final float spaceMdDp = 12f;
    public final float spaceLgDp = 16f;

    // Material 3 / Apple HIG touch & rail ergonomics
    public final float minTouchTargetDp = 48f;
    public final float iconSizeDp = 24f;
    public final float tileIconSizeDp = 44f;
    public final float sidebarIconSizeDp = 32f;
    public final float sidebarWidthDp = 80f;
    public final float tabPeekDp = 40f;

    // Radii & borders
    public final float radiusSmDp = 12f;
    public final float radiusMdDp = 16f;
    public final float borderWidthDp = 0f;

    // Typography scale
    public final float textMicroSp = 11f;
    public final float textCaptionSp = 12f;
    public final float textBodySp = 14f;

    public final float overlayOpacity;
    public final String fontStyle;

    public ThemeTokens(
            int surfaceColor,
            int surfacePressedColor,
            int subtleActiveSurfaceColor,
            int activeSurfaceColor,
            int tabActiveSurfaceColor,
            int barSurfaceColor,
            int borderColor,
            int accentColor,
            int dangerFillColor,
            int dangerBorderColor,
            int textPrimaryColor,
            int activeTextColor,
            int tabActiveTextColor,
            int textMutedColor,
            String cornerShape,
            float overlayOpacity,
            String fontStyle) {
        this.surfaceColor = surfaceColor;
        this.surfacePressedColor = surfacePressedColor;
        this.subtleActiveSurfaceColor = subtleActiveSurfaceColor;
        this.activeSurfaceColor = activeSurfaceColor;
        this.tabActiveSurfaceColor = tabActiveSurfaceColor;
        this.barSurfaceColor = barSurfaceColor;
        this.borderColor = borderColor;
        this.accentColor = accentColor;
        this.dangerFillColor = dangerFillColor;
        this.dangerBorderColor = dangerBorderColor;
        this.textPrimaryColor = textPrimaryColor;
        this.activeTextColor = activeTextColor;
        this.tabActiveTextColor = tabActiveTextColor;
        this.textMutedColor = textMutedColor;
        this.cornerShape = cornerShape;
        this.overlayOpacity = overlayOpacity;
        this.fontStyle = fontStyle;
    }

    public static ThemeTokens fromProfile(ProfileModel profile) {
        int accent = safeColor(profile != null ? profile.accentColor : "#FF5A1F", "#FF5A1F");
        int activeSurface = Color.argb(0xD9, Color.red(accent), Color.green(accent), Color.blue(accent));
        int activeText = contrastTextFor(accent);
        int tabActiveSurface = activeSurface;
        int tabActiveText = activeText;
        String shape = (profile != null && profile.cornerShape != null && !profile.cornerShape.isEmpty())
                ? profile.cornerShape
                : "squircle";
        float overlay = profile != null ? profile.overlayOpacity : 0.55f;
        String font = (profile != null && profile.fontStyle != null) ? profile.fontStyle : "monospace";

        return new ThemeTokens(
                Color.parseColor("#CC1C1E22"),
                Color.parseColor("#E6323742"),
                Color.parseColor("#E62A3646"),
                activeSurface,
                tabActiveSurface,
                Color.parseColor("#CC15171B"),
                Color.parseColor("#444954"),
                accent,
                Color.parseColor("#D9B91C1C"),
                Color.parseColor("#EF4444"),
                Color.parseColor("#F4F4F5"),
                activeText,
                tabActiveText,
                Color.parseColor("#A1A1AA"),
                shape,
                overlay,
                font);
    }

    private static int contrastTextFor(int color) {
        double lum = (0.299 * Color.red(color) + 0.587 * Color.green(color) + 0.114 * Color.blue(color)) / 255.0;
        return Color.parseColor(lum > 0.62 ? "#111214" : "#FFFFFF");
    }

    public static int safeColor(String hex, String fallback) {
        try {
            return Color.parseColor(hex);
        } catch (IllegalArgumentException e) {
            return Color.parseColor(fallback);
        }
    }
}
