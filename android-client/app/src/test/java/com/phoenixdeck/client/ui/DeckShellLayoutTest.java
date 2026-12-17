package com.phoenixdeck.client.ui;

import static org.junit.Assert.assertEquals;

import org.junit.Test;

public class DeckShellLayoutTest {

    @Test
    public void desktopWallpaperOverridesPreviouslySelectedCustomImageAsset() {
        assertEquals(
                "desktop_wallpaper.jpg",
                DeckShellLayout.resolveBackgroundAsset("desktop_wallpaper", "ageiv_screen_2.png"));
        assertEquals(
                "desktop_wallpaper.jpg",
                DeckShellLayout.resolveBackgroundAsset("desktop_wallpaper", null));
    }

    @Test
    public void customImageAndSolidModesResolveExpectedAssets() {
        assertEquals(
                "ageiv_screen_2.png",
                DeckShellLayout.resolveBackgroundAsset("image", " ageiv_screen_2.png "));
        assertEquals("", DeckShellLayout.resolveBackgroundAsset("image", null));
        assertEquals("", DeckShellLayout.resolveBackgroundAsset("solid", "ageiv_screen_2.png"));
    }
}
