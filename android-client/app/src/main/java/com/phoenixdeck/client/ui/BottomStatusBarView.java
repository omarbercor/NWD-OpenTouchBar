package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.model.MediaStateModel;
import com.phoenixdeck.client.model.TelemetrySnapshot;
import com.phoenixdeck.client.network.DeckUiState.Status;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

/**
 * Bottom bar: Page Dots (when >1) | Media Title | Telemetry | Mouse | Keyboard | Settings | Link | Clock.
 */
public final class BottomStatusBarView extends LinearLayout {

    public interface Callbacks {
        void onStatusClick();
        void onTouchpadClick();
        void onKeyboardClick();
    }

    private final PageDotsBarView pageDotsBar;
    private final BottomBarMediaSlot mediaSlot;
    private final TelemetryStripView telemetryStripView;
    private final ImageView touchpadIconView;
    private final ImageView keyboardIconView;
    private final ImageView settingsIconView;
    private final ImageView connectionIconView;
    private final TextView clockView;
    private final Handler clockHandler = new Handler(Looper.getMainLooper());
    private final SimpleDateFormat clockFmt = new SimpleDateFormat("HH:mm", Locale.getDefault());
    private final Runnable clockTick = this::tickClock;

    private PageDotsBarView.OnPageSelectedListener pageSelectedListener;
    private boolean clockRunning;
    private String lastConnKey = "";
    private int lastActionTint = 0;
    private String lastThemeKey = "";

    public BottomStatusBarView(Context context, ThemeTokens tokens, Callbacks callbacks) {
        super(context);
        setOrientation(HORIZONTAL);
        setGravity(Gravity.CENTER_VERTICAL);
        setMinimumHeight(dp(40));
        setPadding(dp(tokens.spaceLgDp), dp(tokens.spaceXsDp), dp(tokens.spaceLgDp), dp(tokens.spaceXsDp));
        applyTheme(tokens);

        pageDotsBar = new PageDotsBarView(context, page -> {
            if (pageSelectedListener != null) pageSelectedListener.onPageSelected(page);
        });
        LayoutParams dotsLp = new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT);
        dotsLp.rightMargin = dp(tokens.spaceSmDp);
        addView(pageDotsBar, dotsLp);

        mediaSlot = new BottomBarMediaSlot(context, tokens);
        LayoutParams mediaLp = new LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f);
        mediaLp.rightMargin = dp(tokens.spaceMdDp);
        addView(mediaSlot, mediaLp);

        telemetryStripView = new TelemetryStripView(context, tokens);
        addView(telemetryStripView, new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT));

        touchpadIconView = buildIconButton(context, dp(2), () -> {
            Haptics.tap(this);
            callbacks.onTouchpadClick();
        });
        addView(touchpadIconView);

        keyboardIconView = buildIconButton(context, dp(2), () -> {
            Haptics.tap(this);
            callbacks.onKeyboardClick();
        });
        addView(keyboardIconView);

        settingsIconView = buildIconButton(context, dp(2), callbacks::onStatusClick);
        addView(settingsIconView);
        applyActionIconsTint(tokens.textMutedColor);

        connectionIconView = buildIconButton(context, dp(2), callbacks::onStatusClick);
        addView(connectionIconView);

        clockView = new TextView(context);
        clockView.setText(clockFmt.format(new Date()));
        clockView.setTextColor(tokens.textPrimaryColor);
        clockView.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textBodySp);
        clockView.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        clockView.setGravity(Gravity.END);
        LayoutParams clockLp = new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT);
        clockLp.leftMargin = dp(tokens.spaceSmDp);
        addView(clockView, clockLp);
    }

    public void setOnPageSelectedListener(PageDotsBarView.OnPageSelectedListener listener) {
        this.pageSelectedListener = listener;
    }

    public void renderPageDots(int pageCount, int currentPage, ThemeTokens tokens) {
        pageDotsBar.render(pageCount, currentPage, tokens);
    }

    private ImageView buildIconButton(Context context, int leftMarginPx, Runnable onClick) {
        ImageView iv = new ImageView(context);
        int size = dp(28);
        int pad = dp(5);
        iv.setPadding(pad, pad, pad, pad);
        iv.setScaleType(ImageView.ScaleType.FIT_CENTER);
        iv.setClickable(true);
        iv.setOnClickListener(v -> onClick.run());
        LayoutParams lp = new LayoutParams(size, size);
        lp.leftMargin = leftMarginPx;
        iv.setLayoutParams(lp);
        return iv;
    }

    public void applyTheme(ThemeTokens tokens) {
        String key = tokens.barSurfaceColor + "|" + tokens.borderColor + "|" + tokens.cornerShape;
        if (key.equals(lastThemeKey)) return;
        lastThemeKey = key;
        setBackground(new SquircleDrawable(
                tokens.barSurfaceColor, tokens.borderColor,
                dp(tokens.radiusSmDp), dp(tokens.borderWidthDp), tokens.cornerShape));
    }

    public void render(
            TelemetrySnapshot telemetry, MediaStateModel mediaState,
            Status status, String ignoredStatusDetail, ThemeTokens tokens) {
        applyTheme(tokens);
        clockView.setTextColor(tokens.textPrimaryColor);
        applyActionIconsTint(tokens.textMutedColor);
        String iconKey = TelemetryLevelStyle.statusIconKey(status);
        String ledHex = TelemetryLevelStyle.statusLedHex(status);
        String connKey = iconKey + "|" + ledHex;
        if (!connKey.equals(lastConnKey)) {
            lastConnKey = connKey;
            int resId = "link".equals(iconKey) ? R.drawable.ic_lucide_link : R.drawable.ic_lucide_unlink;
            BottomBarMediaSlot.applyTint(connectionIconView, resId, Color.parseColor(ledHex));
        }

        telemetryStripView.render(telemetry, tokens);
        mediaSlot.render(mediaState, tokens);
    }

    private void applyActionIconsTint(int tint) {
        if (lastActionTint == tint) return;
        lastActionTint = tint;
        BottomBarMediaSlot.applyTint(touchpadIconView, R.drawable.ic_lucide_mouse, tint);
        BottomBarMediaSlot.applyTint(keyboardIconView, R.drawable.ic_lucide_keyboard, tint);
        BottomBarMediaSlot.applyTint(settingsIconView, R.drawable.ic_lucide_settings, tint);
    }

    private void tickClock() { if (!clockRunning) return; clockView.setText(clockFmt.format(new Date())); clockHandler.postDelayed(clockTick, 1000L); }
    public void startClock() { if (!clockRunning) { clockRunning = true; tickClock(); } }
    public void stopClock() { clockRunning = false; clockHandler.removeCallbacks(clockTick); }
    private int dp(float v) { return Math.round(v * getResources().getDisplayMetrics().density); }
}
