package com.phoenixdeck.client.storage;

import android.content.Context;
import android.content.SharedPreferences;

/**
 * Stores the PhoenixDeck USB pairing token in private SharedPreferences.
 */
public final class TokenStore {

    private static final String PREFS_NAME = "phoenixdeck_prefs";
    private static final String KEY_PAIRING_TOKEN = "pairing_token";

    private final SharedPreferences prefs;

    public TokenStore(Context context) {
        this.prefs = context.getApplicationContext()
                .getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE);
    }

    public String getToken() {
        String value = prefs.getString(KEY_PAIRING_TOKEN, "");
        return value != null ? value.trim() : "";
    }

    public void saveToken(String token) {
        String clean = token != null ? token.trim() : "";
        prefs.edit().putString(KEY_PAIRING_TOKEN, clean).apply();
    }
}
