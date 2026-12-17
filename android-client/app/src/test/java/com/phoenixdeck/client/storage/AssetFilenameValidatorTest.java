package com.phoenixdeck.client.storage;

import org.junit.Test;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

public final class AssetFilenameValidatorTest {

    @Test
    public void acceptsValidAssetFilenames() {
        assertTrue(AssetCache.isValidFilename("desktop_wallpaper.jpg"));
        assertTrue(AssetCache.isValidFilename("aoe4-bg_01.png"));
    }

    @Test
    public void rejectsPathTraversalAndUnsafeNames() {
        assertFalse(AssetCache.isValidFilename(null));
        assertFalse(AssetCache.isValidFilename(""));
        assertFalse(AssetCache.isValidFilename(".hidden"));
        assertFalse(AssetCache.isValidFilename("../secret.jpg"));
        assertFalse(AssetCache.isValidFilename("sub/file.jpg"));
        assertFalse(AssetCache.isValidFilename("sub\\file.jpg"));
    }
}
