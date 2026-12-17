package com.phoenixdeck.client.ui;

import android.animation.ObjectAnimator;
import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.view.View;
import android.view.animation.LinearInterpolator;
import android.widget.FrameLayout;
import android.widget.ImageView;

import com.phoenixdeck.client.model.PowerStateModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.system.ScreenController.DisplayMode;
import com.phoenixdeck.client.ui.theme.LucideIconRegistry;

/**
 * Full-screen overlay rendering icon-only Windows lock and power-transition screens,
 * or pure blackout when the host display sleeps, suspends, shuts down, or disconnects.
 */
public final class PowerOverlayView extends FrameLayout {

    private static final String WALLPAPER_ASSET = "desktop_wallpaper.jpg";
    private static final float LOCK_SCRIM_ALPHA = 0.62f;
    private static final float TRANSITION_SCRIM_ALPHA = 0.78f;
    private static final long FADE_DURATION_MS = 220L;

    private final AssetCache assetCache;
    private final ImageView wallpaperView;
    private final View scrimView;
    private final FrameLayout badgeFrame;
    private final ImageView badgeIcon;

    private ObjectAnimator spinAnimator;
    private DisplayMode currentMode = DisplayMode.ACTIVE;
    private String currentStateKey = "";
    private int lastWallpaperRev = -1;
    private Runnable onBlackoutTap;

    public PowerOverlayView(Context context, AssetCache assetCache) {
        super(context);
        this.assetCache = assetCache;

        setClickable(true);
        setFocusable(true);
        setVisibility(View.GONE);
        setAlpha(0f);
        setBackgroundColor(Color.BLACK);

        wallpaperView = new ImageView(context);
        wallpaperView.setScaleType(ImageView.ScaleType.CENTER_CROP);
        wallpaperView.setVisibility(View.GONE);
        addView(wallpaperView, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));

        scrimView = new View(context);
        scrimView.setBackgroundColor(Color.BLACK);
        scrimView.setAlpha(LOCK_SCRIM_ALPHA);
        scrimView.setVisibility(View.GONE);
        addView(scrimView, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));

        badgeFrame = buildBadgeFrame(context);
        badgeIcon = (ImageView) badgeFrame.getChildAt(0);
        LayoutParams badgeLp = new LayoutParams(dp(context, 84), dp(context, 84));
        badgeLp.gravity = Gravity.CENTER;
        addView(badgeFrame, badgeLp);

        setOnClickListener(v -> {
            if (currentMode == DisplayMode.BLACKOUT && onBlackoutTap != null) {
                onBlackoutTap.run();
            }
        });
    }

    public void setOnBlackoutTapListener(Runnable listener) {
        this.onBlackoutTap = listener;
    }

    public void render(DisplayMode mode, PowerStateModel powerState, int assetRevision) {
        String stateKey = powerState.state + "|" + powerState.idleMode;
        boolean changed = mode != currentMode || !stateKey.equals(currentStateKey);
        boolean showsWallpaper = mode == DisplayMode.LOCK_SCREENSAVER || mode == DisplayMode.POWER_TRANSITION;
        if (!changed && !(showsWallpaper && assetRevision != lastWallpaperRev)) {
            return;
        }
        currentMode = mode;
        currentStateKey = stateKey;

        if (mode == DisplayMode.ACTIVE) {
            stopSpin();
            animate().cancel();
            if (getVisibility() == View.VISIBLE) {
                animate().alpha(0f).setDuration(FADE_DURATION_MS)
                        .withEndAction(() -> setVisibility(View.GONE)).start();
            }
            return;
        }

        if (mode == DisplayMode.LOCK_SCREENSAVER) {
            stopSpin();
            setBackgroundColor(Color.parseColor("#0C0D10"));
            bindWallpaper(assetRevision);
            scrimView.setAlpha(LOCK_SCRIM_ALPHA);
            scrimView.setVisibility(View.VISIBLE);
            badgeIcon.setImageResource(LucideIconRegistry.getDrawableRes("lock"));
            badgeFrame.setVisibility(View.VISIBLE);
        } else if (mode == DisplayMode.POWER_TRANSITION) {
            setBackgroundColor(Color.parseColor("#0C0D10"));
            bindWallpaper(assetRevision);
            scrimView.setAlpha(TRANSITION_SCRIM_ALPHA);
            scrimView.setVisibility(View.VISIBLE);
            bindTransitionIcon(powerState.state);
            badgeFrame.setVisibility(View.VISIBLE);
        } else {
            stopSpin();
            setBackgroundColor(Color.BLACK);
            wallpaperView.setVisibility(View.GONE);
            scrimView.setVisibility(View.GONE);
            badgeFrame.setVisibility(View.GONE);
        }

        animate().cancel();
        if (getVisibility() != View.VISIBLE) {
            setAlpha(0f);
            setVisibility(View.VISIBLE);
        }
        animate().alpha(1f).setDuration(FADE_DURATION_MS).withEndAction(null).start();
    }

    private void bindTransitionIcon(String state) {
        if ("restarting".equals(state)) {
            badgeIcon.setImageResource(LucideIconRegistry.getDrawableRes("refresh"));
            startSpin();
        } else {
            stopSpin();
            String iconKey = ("shutting_down".equals(state) || "shutdown".equals(state)) ? "power" : "moon";
            badgeIcon.setImageResource(LucideIconRegistry.getDrawableRes(iconKey));
        }
    }

    private void startSpin() {
        if (spinAnimator != null && spinAnimator.isRunning()) return;
        spinAnimator = ObjectAnimator.ofFloat(badgeIcon, "rotation", 0f, 360f);
        spinAnimator.setDuration(2400L);
        spinAnimator.setInterpolator(new LinearInterpolator());
        spinAnimator.setRepeatCount(ValueAnimator.INFINITE);
        spinAnimator.start();
    }

    private void stopSpin() {
        if (spinAnimator != null) {
            spinAnimator.cancel();
            spinAnimator = null;
        }
        badgeIcon.setRotation(0f);
    }

    private void bindWallpaper(int assetRevision) {
        lastWallpaperRev = assetRevision;
        Bitmap bmp = assetCache.decodeBitmap(WALLPAPER_ASSET);
        if (bmp != null) {
            wallpaperView.setImageBitmap(bmp);
            wallpaperView.setVisibility(View.VISIBLE);
        } else {
            wallpaperView.setImageDrawable(null);
            wallpaperView.setVisibility(View.GONE);
        }
    }

    private static FrameLayout buildBadgeFrame(Context context) {
        FrameLayout badge = new FrameLayout(context);
        GradientDrawable bg = new GradientDrawable();
        bg.setShape(GradientDrawable.OVAL);
        bg.setColor(Color.parseColor("#88121418"));
        bg.setStroke(dp(context, 1), Color.parseColor("#33FFFFFF"));
        badge.setBackground(bg);

        ImageView icon = new ImageView(context);
        icon.setImageResource(LucideIconRegistry.getDrawableRes("lock"));
        icon.setColorFilter(Color.parseColor("#E2E8F0"));
        int iconSize = dp(context, 36);
        LayoutParams iconLp = new LayoutParams(iconSize, iconSize);
        iconLp.gravity = Gravity.CENTER;
        badge.addView(icon, iconLp);
        return badge;
    }

    private static int dp(Context context, int value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
