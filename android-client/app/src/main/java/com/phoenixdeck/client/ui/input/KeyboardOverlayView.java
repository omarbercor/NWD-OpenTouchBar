package com.phoenixdeck.client.ui.input;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.inputmethod.InputMethodManager;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Top-docked remote keyboard overlay bridging the Android IME + sticky PC auxiliary keys.
 */
public final class KeyboardOverlayView extends LinearLayout {

    public interface Callbacks {
        void onSwitchToTouchpad();
        void onClosed();
    }

    private final RemoteInputSender sender;
    private final Callbacks callbacks;
    private final KeyboardAuxBar auxBar;
    private final RemoteImeInputField imeInput;
    private final TextView livePreview;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable clearPreviewTask = () -> setPreviewText("");
    private final float density;
    private final StringBuilder previewBuf = new StringBuilder();

    public KeyboardOverlayView(
            Context context, ThemeTokens tokens, RemoteInputSender sender, Callbacks callbacks) {
        super(context);
        this.sender = sender;
        this.callbacks = callbacks;
        this.density = context.getResources().getDisplayMetrics().density;

        setOrientation(VERTICAL);
        setBackgroundColor(Color.parseColor("#E60D0F13"));
        setPadding(dp(12), dp(8), dp(12), dp(8));
        setClickable(true);
        setVisibility(GONE);

        addView(buildHeader(context, tokens), new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT));

        FrameLayout inputBox = new FrameLayout(context);
        livePreview = buildPreviewStrip(context, tokens);
        inputBox.addView(livePreview, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        imeInput = new RemoteImeInputField(context, new RemoteImeInputField.Listener() {
            @Override public void onCommitText(String text) { handleImeCommit(text); }
            @Override public void onSpecialKey(String key, String preview) { handleSpecialKey(key, preview); }
        });
        inputBox.addView(imeInput, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        LayoutParams boxLp = new LayoutParams(LayoutParams.MATCH_PARENT, dp(36));
        boxLp.topMargin = dp(6);
        addView(inputBox, boxLp);

        auxBar = new KeyboardAuxBar(context, tokens, sender);
        LayoutParams auxLp = new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT);
        auxLp.topMargin = dp(6);
        addView(auxBar, auxLp);
        setPreviewText("");
    }

    public void show(ThemeTokens tokens) {
        auxBar.applyTheme(tokens);
        setPreviewText("");
        setVisibility(VISIBLE);
        bringToFront();
        handler.postDelayed(this::openSoftKeyboard, 70L);
    }

    public void hide() {
        handler.removeCallbacks(clearPreviewTask);
        auxBar.clearModifiers();
        hideSoftKeyboard();
        if (getVisibility() != GONE) {
            setVisibility(GONE);
            if (callbacks != null) callbacks.onClosed();
        }
    }

    public boolean isShowing() {
        return getVisibility() == VISIBLE;
    }

    private void openSoftKeyboard() {
        if (!isShowing()) return;
        imeInput.requestFocus();
        InputMethodManager imm = (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
        if (imm != null) imm.showSoftInput(imeInput, InputMethodManager.SHOW_IMPLICIT);
    }

    private void hideSoftKeyboard() {
        imeInput.clearFocus();
        InputMethodManager imm = (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
        if (imm != null) imm.hideSoftInputFromWindow(imeInput.getWindowToken(), 0);
    }

    private LinearLayout buildHeader(Context context, ThemeTokens tokens) {
        LinearLayout bar = InputOverlayHeader.build(
                context, tokens, density, R.drawable.ic_lucide_keyboard, "Teclado", this::hide);
        InputOverlayHeader.addPillBeforeClose(
                bar, context, density, R.drawable.ic_lucide_keyboard, "Mostrar teclado", this::openSoftKeyboard);
        InputOverlayHeader.addPillBeforeClose(bar, context, density, R.drawable.ic_lucide_mouse, "Rat\u00f3n", () -> {
            auxBar.clearModifiers();
            hideSoftKeyboard();
            setVisibility(GONE);
            if (callbacks != null) callbacks.onSwitchToTouchpad();
        });
        return bar;
    }

    private TextView buildPreviewStrip(Context context, ThemeTokens tokens) {
        TextView tv = new TextView(context);
        tv.setGravity(Gravity.CENTER_VERTICAL);
        tv.setPadding(dp(12), 0, dp(12), 0);
        tv.setSingleLine(true);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        tv.setTypeface(Typeface.MONOSPACE);
        tv.setBackground(new SquircleDrawable(
                Color.parseColor("#161920"), Color.parseColor("#2A2F3A"), dp(10), Math.max(1f, density), tokens.cornerShape));
        return tv;
    }

    private void handleImeCommit(String text) {
        if (text == null || text.isEmpty()) return;
        if (auxBar.hasActiveModifiers() && text.length() == 1) {
            sender.sendKeyInput(text, auxBar.consumeActiveModifiers());
        } else {
            auxBar.consumeActiveModifiers();
            sender.sendTextInput(text);
        }
        appendPreview(text);
    }

    private void handleSpecialKey(String keyName, String previewToken) {
        sender.sendKeyInput(keyName, auxBar.consumeActiveModifiers());
        if (previewToken != null) appendPreview(previewToken);
    }

    private void appendPreview(String token) {
        previewBuf.append(token);
        if (previewBuf.length() > 48) previewBuf.delete(0, previewBuf.length() - 48);
        livePreview.setText(previewBuf.toString());
        livePreview.setTextColor(Color.parseColor("#F4F4F5"));
        handler.removeCallbacks(clearPreviewTask);
        handler.postDelayed(clearPreviewTask, 1800L);
    }

    private void setPreviewText(String text) {
        previewBuf.setLength(0);
        if (text.isEmpty()) {
            livePreview.setText("Escribe aqu\u00ed o usa las teclas PC de abajo");
            livePreview.setTextColor(Color.parseColor("#6B7280"));
        } else {
            livePreview.setText(text);
            livePreview.setTextColor(Color.parseColor("#F4F4F5"));
        }
    }

    private int dp(float v) { return Math.round(v * density); }
}
