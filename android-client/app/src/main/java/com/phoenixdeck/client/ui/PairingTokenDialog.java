package com.phoenixdeck.client.ui;

import android.app.AlertDialog;
import android.content.Context;
import android.text.InputType;
import android.widget.EditText;

/**
 * Prompts the user to enter and save the daemon pairing token.
 */
public final class PairingTokenDialog {

    public interface OnTokenSavedListener {
        void onTokenSaved(String token);
    }

    private PairingTokenDialog() {}

    public static void show(Context context, String currentToken, OnTokenSavedListener listener) {
        EditText input = new EditText(context);
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        input.setHint("Paste 64-char pairing_token");
        input.setText(currentToken);

        new AlertDialog.Builder(context)
                .setTitle("Pairing Token")
                .setView(input)
                .setPositiveButton("Connect", (dialog, which) -> {
                    String entered = input.getText() != null ? input.getText().toString().trim() : "";
                    listener.onTokenSaved(entered);
                })
                .setNegativeButton("Cancel", null)
                .show();
    }
}
