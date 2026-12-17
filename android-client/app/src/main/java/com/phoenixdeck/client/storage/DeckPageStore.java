package com.phoenixdeck.client.storage;

import android.content.Context;
import android.content.SharedPreferences;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Remembers the active page index per profile across app switches and restarts.
 */
public final class DeckPageStore {

    private static final String PREFS_NAME = "phoenixdeck_pages";
    private final SharedPreferences prefs;
    private final Map<String, Integer> memory = new ConcurrentHashMap<>();

    public DeckPageStore(Context context) {
        this.prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE);
    }

    public int getPage(String profileId) {
        if (profileId == null || profileId.isEmpty()) return 0;
        Integer cached = memory.get(profileId);
        if (cached != null) return Math.max(0, cached);
        int stored = Math.max(0, prefs.getInt(profileId, 0));
        memory.put(profileId, stored);
        return stored;
    }

    public void savePage(String profileId, int page) {
        if (profileId == null || profileId.isEmpty()) return;
        int safe = Math.max(0, page);
        memory.put(profileId, safe);
        prefs.edit().putInt(profileId, safe).apply();
    }
}
