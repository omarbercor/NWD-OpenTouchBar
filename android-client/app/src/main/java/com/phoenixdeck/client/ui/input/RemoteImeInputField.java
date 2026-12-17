package com.phoenixdeck.client.ui.input;

import android.content.Context;
import android.graphics.Color;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputConnectionWrapper;
import android.widget.EditText;

/**
 * Invisible EditText bridge capturing live Android IME commits, backspaces, and special keys
 * without extract-UI fullscreen overlays in landscape mode.
 */
final class RemoteImeInputField extends EditText {

    interface Listener {
        void onCommitText(String text);
        void onSpecialKey(String keyName, String previewToken);
    }

    private final Listener listener;

    RemoteImeInputField(Context context, Listener listener) {
        super(context);
        this.listener = listener;
        setFocusable(true);
        setFocusableInTouchMode(true);
        setCursorVisible(false);
        setBackgroundColor(Color.TRANSPARENT);
        setTextColor(Color.TRANSPARENT);
        setHighlightColor(Color.TRANSPARENT);
        setLongClickable(false);
        setInputType(InputType.TYPE_CLASS_TEXT
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
                | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD);
        setImeOptions(EditorInfo.IME_FLAG_NO_EXTRACT_UI
                | EditorInfo.IME_FLAG_NO_FULLSCREEN
                | EditorInfo.IME_ACTION_SEND);
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return true;
    }

    @Override
    public void onEditorAction(int actionCode) {
        if (actionCode == EditorInfo.IME_ACTION_SEND || actionCode == EditorInfo.IME_ACTION_DONE) {
            listener.onSpecialKey("Enter", " \u21b5 ");
        }
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
        outAttrs.inputType = InputType.TYPE_CLASS_TEXT
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
                | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD;
        outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI
                | EditorInfo.IME_FLAG_NO_FULLSCREEN
                | EditorInfo.IME_ACTION_SEND;
        InputConnection base = super.onCreateInputConnection(outAttrs);
        if (base == null) {
            return null;
        }
        return new InputConnectionWrapper(base, true) {
            @Override
            public boolean commitText(CharSequence text, int newCursorPosition) {
                if (text != null && text.length() > 0) {
                    listener.onCommitText(text.toString());
                }
                return true;
            }

            @Override
            public boolean deleteSurroundingText(int beforeLength, int afterLength) {
                int count = Math.max(1, Math.min(8, beforeLength));
                for (int i = 0; i < count; i++) {
                    listener.onSpecialKey("Backspace", "\u232b");
                }
                return true;
            }

            @Override
            public boolean sendKeyEvent(KeyEvent event) {
                if (event.getAction() == KeyEvent.ACTION_DOWN && dispatchKeyCode(event.getKeyCode())) {
                    return true;
                }
                return super.sendKeyEvent(event);
            }
        };
    }

    private boolean dispatchKeyCode(int keyCode) {
        switch (keyCode) {
            case KeyEvent.KEYCODE_DEL: listener.onSpecialKey("Backspace", "\u232b"); return true;
            case KeyEvent.KEYCODE_ENTER: listener.onSpecialKey("Enter", " \u21b5 "); return true;
            case KeyEvent.KEYCODE_TAB: listener.onSpecialKey("Tab", " \u21e5 "); return true;
            case KeyEvent.KEYCODE_ESCAPE: listener.onSpecialKey("Esc", " [Esc] "); return true;
            case KeyEvent.KEYCODE_DPAD_LEFT: listener.onSpecialKey("Left", null); return true;
            case KeyEvent.KEYCODE_DPAD_UP: listener.onSpecialKey("Up", null); return true;
            case KeyEvent.KEYCODE_DPAD_DOWN: listener.onSpecialKey("Down", null); return true;
            case KeyEvent.KEYCODE_DPAD_RIGHT: listener.onSpecialKey("Right", null); return true;
            default: return false;
        }
    }
}
