package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.LinearLayout;

import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Horizontal page dot indicator displayed below the grid only when more than 1 page exists.
 */
public final class PageDotsBarView extends LinearLayout {

    public interface OnPageSelectedListener {
        void onPageSelected(int page);
    }

    private final OnPageSelectedListener listener;
    private String lastRenderKey = "";

    public PageDotsBarView(Context context, OnPageSelectedListener listener) {
        super(context);
        this.listener = listener;
        setOrientation(HORIZONTAL);
        setGravity(Gravity.CENTER);
        setVisibility(GONE);
    }

    public void render(int pageCount, int currentPage, ThemeTokens tokens) {
        if (pageCount <= 1) {
            lastRenderKey = "";
            setVisibility(GONE);
            if (getChildCount() > 0) {
                removeAllViews();
            }
            return;
        }
        setVisibility(VISIBLE);
        String key = pageCount + "|" + currentPage + "|" + tokens.accentColor;
        if (key.equals(lastRenderKey)) {
            return;
        }
        lastRenderKey = key;
        removeAllViews();

        int touchW = dp(26);
        int touchH = dp(20);
        int dotH = dp(6);
        int activeW = dp(18);
        int inactiveW = dp(6);
        int inactiveColor = Color.parseColor("#52525B");

        for (int i = 0; i < pageCount; i++) {
            final int pageIndex = i;
            boolean active = i == currentPage;

            FrameLayout hitTarget = new FrameLayout(getContext());
            hitTarget.setClickable(true);
            hitTarget.setLayoutParams(new LayoutParams(touchW, touchH));
            hitTarget.setOnClickListener(v -> listener.onPageSelected(pageIndex));

            View dot = new View(getContext());
            GradientDrawable shape = new GradientDrawable();
            shape.setCornerRadius(dp(3));
            shape.setColor(active ? tokens.accentColor : inactiveColor);
            dot.setBackground(shape);
            dot.setLayoutParams(new FrameLayout.LayoutParams(
                    active ? activeW : inactiveW, dotH, Gravity.CENTER));
            hitTarget.addView(dot);
            addView(hitTarget);
        }
    }

    private int dp(float v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }
}
