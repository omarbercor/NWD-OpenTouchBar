package com.phoenixdeck.client.ui;

import android.animation.ObjectAnimator;
import android.content.Context;
import android.graphics.Typeface;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.model.OpenWindowModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Full-width top bar rendering open-window tabs with audio mute badges and long-press wobble close.
 */
public final class TopTabsBarView extends HorizontalScrollView {

    public interface Callbacks {
        void onWindowTabClick(long hwnd);
        void onWindowCloseClick(long hwnd);
        void onWindowMuteClick(String exeName);
    }

    private static final long AUTO_DISARM_MS = 5000L;

    private final AssetCache assetCache;
    private final LinearLayout tabsContainer;
    private final Callbacks callbacks;
    private final Handler disarmHandler = new Handler(Looper.getMainLooper());
    private final Runnable autoDisarmTask = () -> setArmedCloseHwnd(0L);

    private List<OpenWindowModel> lastWindows = new ArrayList<>();
    private ThemeTokens lastTokens = ThemeTokens.fromProfile(null);
    private String lastThemeKey = "";
    private int lastAssetRevision = -1;
    private long armedCloseHwnd = 0L;
    private long renderedArmedHwnd = 0L;
    private OnLayoutChangeListener pendingScrollListener;

    public TopTabsBarView(Context context, AssetCache assetCache, Callbacks callbacks) {
        super(context);
        this.assetCache = assetCache;
        this.callbacks = callbacks;

        setHorizontalScrollBarEnabled(false);
        setOverScrollMode(OVER_SCROLL_NEVER);
        setFillViewport(false);

        tabsContainer = new LinearLayout(context);
        tabsContainer.setOrientation(LinearLayout.HORIZONTAL);
        tabsContainer.setGravity(Gravity.CENTER_VERTICAL);
        addView(tabsContainer, new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT));
    }

    public void render(List<OpenWindowModel> windows, ThemeTokens tokens, int assetRevision) {
        if (armedCloseHwnd != 0L && !containsHwnd(windows, armedCloseHwnd)) {
            armedCloseHwnd = 0L;
            disarmHandler.removeCallbacks(autoDisarmTask);
        }
        String themeKey = tokens.tabActiveSurfaceColor + "|" + tokens.cornerShape + "|" + tokens.accentColor;
        if (windows.equals(lastWindows) && themeKey.equals(lastThemeKey)
                && assetRevision == lastAssetRevision && armedCloseHwnd == renderedArmedHwnd) {
            return;
        }
        lastWindows = new ArrayList<>(windows);
        lastTokens = tokens;
        lastThemeKey = themeKey;
        lastAssetRevision = assetRevision;
        renderedArmedHwnd = armedCloseHwnd;
        rebuildTabs(windows, tokens);
    }

    private void setArmedCloseHwnd(long hwnd) {
        disarmHandler.removeCallbacks(autoDisarmTask);
        if (armedCloseHwnd == hwnd) return;
        armedCloseHwnd = hwnd;
        renderedArmedHwnd = hwnd;
        if (hwnd != 0L) disarmHandler.postDelayed(autoDisarmTask, AUTO_DISARM_MS);
        rebuildTabs(lastWindows, lastTokens);
    }

    private void rebuildTabs(List<OpenWindowModel> windows, ThemeTokens tokens) {
        if (pendingScrollListener != null) {
            tabsContainer.removeOnLayoutChangeListener(pendingScrollListener);
            pendingScrollListener = null;
        }
        cancelTabAnimations();
        tabsContainer.removeAllViews();
        if (windows.isEmpty()) {
            tabsContainer.addView(buildEmptyLabel(tokens));
            return;
        }

        Map<String, Integer> exeCounts = countExecutables(windows);
        final int peekPx = dp(tokens.tabPeekDp);
        View activeTabView = null;

        for (int i = 0; i < windows.size(); i++) {
            OpenWindowModel win = windows.get(i);
            Integer count = exeCounts.get(win.exeName.toLowerCase(Locale.US));
            boolean duplicateExe = count != null && count > 1;
            boolean armed = win.hwnd == armedCloseHwnd;
            LinearLayout tab = WindowTabChipFactory.createChip(
                    getContext(), win, duplicateExe, armed, i, tokens, assetCache,
                    v -> {
                        if (armedCloseHwnd != 0L) {
                            long prevArmed = armedCloseHwnd;
                            setArmedCloseHwnd(0L);
                            if (prevArmed == win.hwnd) return;
                        }
                        scrollTabIntoView(v, peekPx);
                        callbacks.onWindowTabClick(win.hwnd);
                    },
                    v -> { setArmedCloseHwnd(win.hwnd); return true; },
                    v -> { setArmedCloseHwnd(0L); callbacks.onWindowCloseClick(win.hwnd); },
                    v -> callbacks.onWindowMuteClick(win.exeName));
            tabsContainer.addView(tab);
            if (win.isActive) activeTabView = tab;
        }

        if (activeTabView != null && armedCloseHwnd == 0L) {
            scheduleScrollTabIntoView(activeTabView, peekPx);
        }
    }

    private void cancelTabAnimations() {
        for (int i = 0; i < tabsContainer.getChildCount(); i++) {
            View child = tabsContainer.getChildAt(i);
            Object tag = child.getTag();
            if (tag instanceof ObjectAnimator) ((ObjectAnimator) tag).cancel();
            child.setRotation(0f);
        }
    }

    private static boolean containsHwnd(List<OpenWindowModel> windows, long hwnd) {
        for (OpenWindowModel w : windows) if (w.hwnd == hwnd) return true;
        return false;
    }

    private TextView buildEmptyLabel(ThemeTokens tokens) {
        TextView empty = new TextView(getContext());
        empty.setText("No active windows");
        empty.setTextColor(tokens.textMutedColor);
        empty.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textBodySp);
        empty.setTypeface(Typeface.MONOSPACE);
        empty.setMinHeight(dp(tokens.minTouchTargetDp));
        empty.setGravity(Gravity.CENTER_VERTICAL);
        empty.setPadding(dp(tokens.spaceLgDp), dp(tokens.spaceSmDp), dp(tokens.spaceLgDp), dp(tokens.spaceSmDp));
        return empty;
    }

    private static Map<String, Integer> countExecutables(List<OpenWindowModel> windows) {
        Map<String, Integer> exeCounts = new HashMap<>();
        for (OpenWindowModel w : windows) {
            String key = w.exeName.toLowerCase(Locale.US);
            Integer c = exeCounts.get(key);
            exeCounts.put(key, c == null ? 1 : c + 1);
        }
        return exeCounts;
    }

    private void scheduleScrollTabIntoView(final View activeTab, final int peekPx) {
        final OnLayoutChangeListener listener = new OnLayoutChangeListener() {
            @Override public void onLayoutChange(View v, int l, int t, int r, int b, int ol, int ot, int or, int ob) {
                tabsContainer.removeOnLayoutChangeListener(this);
                if (pendingScrollListener == this) pendingScrollListener = null;
                post(() -> scrollTabIntoView(activeTab, peekPx));
            }
        };
        pendingScrollListener = listener;
        tabsContainer.addOnLayoutChangeListener(listener);
    }

    private void scrollTabIntoView(View tab, int peekPx) {
        if (tab == null || tab.getParent() != tabsContainer) return;
        int vw = getWidth(), cw = tabsContainer.getWidth();
        if (vw <= 0 || cw <= 0) return;
        int targetX = TabScrollMath.computeTargetScrollX(getScrollX(), vw, cw, tab.getLeft(), tab.getRight(), peekPx);
        if (targetX != getScrollX()) smoothScrollTo(targetX, 0);
    }

    private int dp(float v) { return Math.round(v * getResources().getDisplayMetrics().density); }
}
