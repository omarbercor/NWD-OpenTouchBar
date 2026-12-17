package com.phoenixdeck.client.storage;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Locale;

/**
 * Streaming HTTP binary downloader and SHA-256 local disk cache for tablet wallpapers/icons.
 */
public final class AssetCache {

    private static final int CONNECT_TIMEOUT_MS = 3000;
    private static final int READ_TIMEOUT_MS = 8000;

    private final File assetsDir;

    public AssetCache(Context context) {
        this.assetsDir = new File(context.getApplicationContext().getFilesDir(), "assets");
        if (!assetsDir.exists()) {
            assetsDir.mkdirs();
        }
    }

    /** Validates an asset filename against path traversal and unsafe characters. */
    public static boolean isValidFilename(String name) {
        if (name == null || name.isEmpty() || name.length() > 96
                || name.startsWith(".") || name.contains("..")) {
            return false;
        }
        for (int i = 0; i < name.length(); i++) {
            char c = name.charAt(i);
            boolean ok = (c >= 'a' && c <= 'z')
                    || (c >= 'A' && c <= 'Z')
                    || (c >= '0' && c <= '9')
                    || c == '_'
                    || c == '-'
                    || c == '.';
            if (!ok) {
                return false;
            }
        }
        return true;
    }

    public boolean hasMatchingHash(String filename, String expectedHash) {
        if (!isValidFilename(filename) || expectedHash == null || expectedHash.isEmpty()) {
            return false;
        }
        File assetFile = assetFile(filename);
        File hashFile = hashFile(filename);
        if (!assetFile.exists() || !hashFile.exists()) {
            return false;
        }
        String stored = readText(hashFile);
        return expectedHash.equals(stored != null ? stored.trim() : null);
    }

    /** Downloads and verifies an asset via HTTP streaming into `filesDir/assets/`. */
    public boolean downloadAsset(
            String host,
            int port,
            String token,
            String filename,
            int width,
            int height,
            String expectedHash) {
        if (!isValidFilename(filename) || token == null || token.isEmpty()) {
            return false;
        }
        HttpURLConnection conn = null;
        File tmpFile = new File(assetsDir, filename + ".tmp");
        try {
            String spec = String.format(
                    Locale.US,
                    "http://%s:%d/api/v1/assets/%s?w=%d&h=%d",
                    host,
                    port,
                    filename,
                    Math.max(320, width),
                    Math.max(240, height));
            conn = (HttpURLConnection) new URL(spec).openConnection();
            conn.setConnectTimeout(CONNECT_TIMEOUT_MS);
            conn.setReadTimeout(READ_TIMEOUT_MS);
            conn.setRequestProperty("Authorization", "Bearer " + token);
            if (conn.getResponseCode() != HttpURLConnection.HTTP_OK) {
                return false;
            }

            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            try (InputStream in = conn.getInputStream();
                 FileOutputStream out = new FileOutputStream(tmpFile)) {
                byte[] buf = new byte[8192];
                int n;
                while ((n = in.read(buf)) >= 0) {
                    out.write(buf, 0, n);
                    digest.update(buf, 0, n);
                }
            }

            String actualHash = toHex(digest.digest());
            if (expectedHash != null && !expectedHash.isEmpty() && !expectedHash.equals(actualHash)) {
                tmpFile.delete();
                return false;
            }

            File target = assetFile(filename);
            if (target.exists()) {
                target.delete();
            }
            if (!tmpFile.renameTo(target)) {
                return false;
            }
            writeText(hashFile(filename), actualHash);
            return true;
        } catch (IOException | NoSuchAlgorithmException e) {
            tmpFile.delete();
            return false;
        } finally {
            if (conn != null) {
                conn.disconnect();
            }
        }
    }

    /** Decodes a cached wallpaper using RGB_565 to minimize RAM usage on legacy tablets. */
    public Bitmap decodeBitmap(String filename) {
        return decodeWithConfig(filename, Bitmap.Config.RGB_565);
    }

    /** Decodes a cached PNG app icon preserving full alpha transparency. */
    public Bitmap decodeIconBitmap(String filename) {
        return decodeWithConfig(filename, Bitmap.Config.ARGB_8888);
    }

    private Bitmap decodeWithConfig(String filename, Bitmap.Config config) {
        if (!isValidFilename(filename)) {
            return null;
        }
        File file = assetFile(filename);
        if (!file.exists()) {
            return null;
        }
        BitmapFactory.Options opts = new BitmapFactory.Options();
        opts.inPreferredConfig = config;
        return BitmapFactory.decodeFile(file.getAbsolutePath(), opts);
    }

    private File assetFile(String filename) {
        return new File(assetsDir, filename);
    }

    private File hashFile(String filename) {
        return new File(assetsDir, filename + ".sha256");
    }

    private static String toHex(byte[] bytes) {
        StringBuilder sb = new StringBuilder(bytes.length * 2);
        for (byte b : bytes) {
            sb.append(Character.forDigit((b >>> 4) & 0xF, 16));
            sb.append(Character.forDigit(b & 0xF, 16));
        }
        return sb.toString();
    }

    private static String readText(File file) {
        try (FileInputStream in = new FileInputStream(file);
             ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            byte[] buf = new byte[256];
            int n;
            while ((n = in.read(buf)) >= 0) {
                out.write(buf, 0, n);
            }
            return new String(out.toByteArray(), StandardCharsets.UTF_8);
        } catch (IOException e) {
            return null;
        }
    }

    private static void writeText(File file, String content) {
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(content.getBytes(StandardCharsets.UTF_8));
        } catch (IOException ignored) {
        }
    }
}
