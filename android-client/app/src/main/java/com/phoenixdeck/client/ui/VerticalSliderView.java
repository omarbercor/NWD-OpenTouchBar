package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.view.MotionEvent;
import android.view.View;

import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Custom vertical touch volume slider with squircle styling and drag jitter protection.
 */
public final class VerticalSliderView extends View {

    public interface OnValueChangeListener {
        void onValueChanged(int value, boolean isFinal);
    }

    private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint trackPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint thumbPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF rect = new RectF();

    private ThemeTokens tokens;
    private String label = "VOL";
    private int value = 50;
    private boolean muted;
    private boolean dragging;
    private OnValueChangeListener listener;

    public VerticalSliderView(Context context, ThemeTokens tokens) {
        super(context);
        applyTheme(tokens);
        textPaint.setTextAlign(Paint.Align.CENTER);
        textPaint.setTypeface(Typeface.MONOSPACE);
    }

    public void applyTheme(ThemeTokens tokens) {
        this.tokens = tokens;
        float radiusPx = dp(tokens.radiusMdDp);
        float strokePx = dp(tokens.borderWidthDp);
        setBackground(new SquircleDrawable(
                tokens.surfaceColor, tokens.borderColor, radiusPx, strokePx, tokens.cornerShape));
        trackPaint.setColor(Color.parseColor("#2A2E36"));
        fillPaint.setColor(muted ? tokens.dangerBorderColor : tokens.accentColor);
        thumbPaint.setColor(tokens.textPrimaryColor);
        textPaint.setColor(tokens.textPrimaryColor);
        invalidate();
    }

    public void setLabel(String label) {
        this.label = label != null ? label : "VOL";
        invalidate();
    }

    public void setOnValueChangeListener(OnValueChangeListener listener) {
        this.listener = listener;
    }

    public void setExternalState(int pct, boolean isMuted) {
        boolean changed = (this.muted != isMuted);
        this.muted = isMuted;
        if (!dragging) {
            int clamped = Math.max(0, Math.min(100, pct));
            if (this.value != clamped) {
                this.value = clamped;
                changed = true;
            }
        }
        if (changed) {
            fillPaint.setColor(muted ? tokens.dangerBorderColor : tokens.accentColor);
            invalidate();
        }
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        float w = getWidth();
        float h = getHeight();
        if (w <= 0f || h <= 0f) {
            return;
        }

        float padV = dp(24);
        float trackW = Math.max(dp(10), w * 0.24f);
        float trackLeft = (w - trackW) * 0.5f;
        float trackRight = trackLeft + trackW;
        float trackTop = padV;
        float trackBottom = h - padV;
        float trackRadius = trackW * 0.5f;

        rect.set(trackLeft, trackTop, trackRight, trackBottom);
        canvas.drawRoundRect(rect, trackRadius, trackRadius, trackPaint);

        float thumbY = VerticalSliderMath.percentToThumbY(value, h, padV);
        rect.set(trackLeft, thumbY, trackRight, trackBottom);
        canvas.drawRoundRect(rect, trackRadius, trackRadius, fillPaint);

        float thumbW = trackW * 1.85f;
        float thumbH = dp(6);
        float thumbLeft = (w - thumbW) * 0.5f;
        rect.set(thumbLeft, thumbY - thumbH * 0.5f, thumbLeft + thumbW, thumbY + thumbH * 0.5f);
        canvas.drawRoundRect(rect, dp(3), dp(3), thumbPaint);

        textPaint.setTextSize(dp(10));
        textPaint.setColor(tokens.textMutedColor);
        canvas.drawText(label, w * 0.5f, dp(15), textPaint);

        textPaint.setColor(tokens.textPrimaryColor);
        String pctText = muted ? "MUTE" : (value + "%");
        canvas.drawText(pctText, w * 0.5f, h - dp(8), textPaint);
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        float padV = dp(24);
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                dragging = true;
                if (getParent() != null) {
                    getParent().requestDisallowInterceptTouchEvent(true);
                }
                updateFromTouch(event.getY(), padV, false);
                return true;
            case MotionEvent.ACTION_MOVE:
                updateFromTouch(event.getY(), padV, false);
                return true;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_CANCEL:
                updateFromTouch(event.getY(), padV, true);
                dragging = false;
                if (getParent() != null) {
                    getParent().requestDisallowInterceptTouchEvent(false);
                }
                return true;
            default:
                return super.onTouchEvent(event);
        }
    }

    private void updateFromTouch(float y, float padV, boolean isFinal) {
        int next = VerticalSliderMath.yToPercent(y, getHeight(), padV);
        if (next != value || isFinal) {
            value = next;
            invalidate();
            if (listener != null) {
                listener.onValueChanged(value, isFinal);
            }
        }
    }

    private float dp(float v) {
        return v * getResources().getDisplayMetrics().density;
    }
}
