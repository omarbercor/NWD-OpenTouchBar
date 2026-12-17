package com.phoenixdeck.client.storage;

import android.content.Context;

import com.phoenixdeck.client.model.ProfileModel;

import org.json.JSONException;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

/**
 * Local disk cache for synced JSON profiles and manifest hashes under `context.filesDir`.
 */
public final class ProfileCache {

    private final File cacheDir;

    public ProfileCache(Context context) {
        this.cacheDir = new File(context.getApplicationContext().getFilesDir(), "profiles");
        if (!cacheDir.exists()) {
            cacheDir.mkdirs();
        }
    }

    public boolean hasMatchingHash(String profileId, String expectedHash) {
        if (!isValidProfileId(profileId) || expectedHash == null || expectedHash.isEmpty()) {
            return false;
        }
        File jsonFile = profileFile(profileId);
        File hashFile = hashFile(profileId);
        if (!jsonFile.exists() || !hashFile.exists()) {
            return false;
        }
        String stored = readText(hashFile);
        return expectedHash.equals(stored != null ? stored.trim() : null);
    }

    public void saveProfile(String profileId, JSONObject profileJson, String manifestHash) {
        if (!isValidProfileId(profileId) || profileJson == null) {
            return;
        }
        writeText(profileFile(profileId), profileJson.toString());
        if (manifestHash != null && !manifestHash.isEmpty()) {
            writeText(hashFile(profileId), manifestHash);
        }
    }

    public ProfileModel loadProfile(String profileId) {
        if (!isValidProfileId(profileId)) {
            return null;
        }
        String raw = readText(profileFile(profileId));
        if (raw == null || raw.isEmpty()) {
            return null;
        }
        try {
            return ProfileModel.fromJson(new JSONObject(raw));
        } catch (JSONException e) {
            return null;
        }
    }

    private File profileFile(String profileId) {
        return new File(cacheDir, profileId + ".json");
    }

    private File hashFile(String profileId) {
        return new File(cacheDir, profileId + ".sha256");
    }

    private static boolean isValidProfileId(String id) {
        if (id == null || id.isEmpty() || id.length() > 64) {
            return false;
        }
        for (int i = 0; i < id.length(); i++) {
            char c = id.charAt(i);
            boolean ok = (c >= 'a' && c <= 'z')
                    || (c >= 'A' && c <= 'Z')
                    || (c >= '0' && c <= '9')
                    || c == '_'
                    || c == '-';
            if (!ok) {
                return false;
            }
        }
        return true;
    }

    private static String readText(File file) {
        if (!file.exists()) {
            return null;
        }
        try (FileInputStream in = new FileInputStream(file);
             ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            byte[] buf = new byte[4096];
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
