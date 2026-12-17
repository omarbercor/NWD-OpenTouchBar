package com.phoenixdeck.client.ui.input;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.ui.Haptics;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Fullscreen remote touchpad overlay with header switch/close actions and physical click buttons.
 */
public final class TouchpadOverlayView extends LinearLayout {

    public interface Callbacks {
        void onSwitchToKeyboard();
        void onClosed();
    }

    private final RemoteInputSender sender;
    private final Callbacks callbacks;
    private final TouchpadGestureSurface gestureSurface;
    private final TextView leftClickBtn;
    private final TextView rightClickBtn;
    private final float density;

    private ThemeTokens currentTokens;
    private boolean leftHeld, rightHeld;

    public TouchpadOverlayView(
            Context context, ThemeTokens tokens, RemoteInputSender sender, Callbacks callbacks) {
        super(context);
        this.sender = sender;
        this.callbacks = callbacks;
        this.currentTokens = tokens;
        this.density = context.getResources().getDisplayMetrics().density;

        setOrientation(VERTICAL);
        setBackgroundColor(Color.parseColor("#0D0F13"));
        setPadding(dp(12), dp(8), dp(12), dp(10));
        setClickable(true);
        setVisibility(GONE);

        addView(buildHeader(context, tokens), new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT));

        gestureSurface = new TouchpadGestureSurface(context, tokens, sender);
        LayoutParams padLp = new LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f);
        padLp.topMargin = dp(8);
        padLp.bottomMargin = dp(8);
        addView(gestureSurface, padLp);

        LinearLayout clickRow = new LinearLayout(context);
        clickRow.setOrientation(HORIZONTAL);
        leftClickBtn = buildClickButton(context, "Clic izquierdo", true);
        rightClickBtn = buildClickButton(context, "Clic derecho", false);
        LayoutParams leftLp = new LayoutParams(0, dp(48), 1f);
        leftLp.rightMargin = dp(6);
        LayoutParams rightLp = new LayoutParams(0, dp(48), 1f);
        rightLp.leftMargin = dp(6);
        clickRow.addView(leftClickBtn, leftLp);
        clickRow.addView(rightClickBtn, rightLp);
        addView(clickRow, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT));
        applyButtonTheme(leftClickBtn, false);
        applyButtonTheme(rightClickBtn, false);
    }

    public void show(ThemeTokens tokens) {
        this.currentTokens = tokens;
        gestureSurface.applyTheme(tokens);
        applyButtonTheme(leftClickBtn, leftHeld);
        applyButtonTheme(rightClickBtn, rightHeld);
        setVisibility(VISIBLE);
        bringToFront();
    }

    public void hide() {
        releaseHeldButtons();
        gestureSurface.cancelActiveGesture();
        if (getVisibility() != GONE) {
            setVisibility(GONE);
            if (callbacks != null) callbacks.onClosed();
        }
    }

    public boolean isShowing() {
        return getVisibility() == VISIBLE;
    }

    private LinearLayout buildHeader(Context context, ThemeTokens tokens) {
        LinearLayout bar = InputOverlayHeader.build(
                context, tokens, density, R.drawable.ic_lucide_mouse, "Touchpad", this::hide);
        InputOverlayHeader.addPillBeforeClose(bar, context, density, R.drawable.ic_lucide_keyboard, "Teclado", () -> {
            setVisibility(GONE);
            releaseHeldButtons();
            gestureSurface.cancelActiveGesture();
            if (callbacks != null) callbacks.onSwitchToKeyboard();
        });
        return bar;
    }

    private TextView buildClickButton(Context context, String label, boolean isLeft) {
        TextView btn = new TextView(context);
        btn.setText(label);
        btn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        btn.setTypeface(Typeface.DEFAULT_BOLD);
        btn.setGravity(Gravity.CENTER);
        btn.setOnTouchListener((v, ev) -> {
            int action = ev.getActionMasked();
            if (action == MotionEvent.ACTION_DOWN) {
                setHeld(isLeft, true);
                Haptics.tap(v);
                sender.sendMouseButton(isLeft ? "left" : "right", "down");
                return true;
            }
            if (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_CANCEL) {
                if (isHeld(isLeft)) {
                    setHeld(isLeft, false);
                    sender.sendMouseButton(isLeft ? "left" : "right", "up");
                }
                return true;
            }
            return false;
        });
        return btn;
    }

    private boolean isHeld(boolean isLeft) { return isLeft ? leftHeld : rightHeld; }

    private void setHeld(boolean isLeft, boolean held) {
        if (isLeft) leftHeld = held; else rightHeld = held;
        applyButtonTheme(isLeft ? leftClickBtn : rightClickBtn, held);
    }

    private void releaseHeldButtons() {
        if (leftHeld) { leftHeld = false; sender.sendMouseButton("left", "up"); }
        if (rightHeld) { rightHeld = false; sender.sendMouseButton("right", "up"); }
        applyButtonTheme(leftClickBtn, false);
        applyButtonTheme(rightClickBtn, false);
    }

    private void applyButtonTheme(TextView btn, boolean pressed) {
        int fill = pressed ? currentTokens.activeSurfaceColor : Color.parseColor("#1A1E26");
        int border = pressed ? currentTokens.accentColor : Color.parseColor("#2E3440");
        int text = pressed ? currentTokens.activeTextColor : Color.parseColor("#E4E4E7");
        btn.setTextColor(text);
        btn.setBackground(new SquircleDrawable(fill, border, dp(12), Math.max(1f, density), currentTokens.cornerShape));
    }

    private int dp(float v) { return Math.round(v * density); }
}
