package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;

import com.phoenixdeck.client.model.ProfileModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.ui.input.KeyboardOverlayView;
import com.phoenixdeck.client.ui.input.RemoteInputSender;
import com.phoenixdeck.client.ui.input.TouchpadOverlayView;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Constructs and updates the 4-zone root shell layout:
 * wallpaper + scrim + TopTabsBarView + mainCanvas + rightSidebar + BottomStatusBarView.
 */
public final class DeckShellLayout {

    public final FrameLayout rootFrame;
    public final TopTabsBarView topTabsBar;
    public final FrameLayout mainCanvas;
    public final LinearLayout rightSidebar;
    public final BottomStatusBarView bottomBar;
    public final PowerOverlayView powerOverlay;
    public TouchpadOverlayView touchpadOverlay;
    public KeyboardOverlayView keyboardOverlay;

    private final AssetCache assetCache;
    private final ImageView wallpaperImageView;
    private final View wallpaperScrimView;

    private String lastBackgroundKey = "";
    private int lastAssetRevision = -1;

    public DeckShellLayout(
            Context context,
            ThemeTokens tokens,
            AssetCache assetCache,
            TopTabsBarView.Callbacks tabCallbacks,
            BottomStatusBarView.Callbacks bottomCallbacks) {
        this.assetCache = assetCache;

        rootFrame = new FrameLayout(context);
        rootFrame.setBackgroundColor(Color.parseColor("#111214"));

        wallpaperImageView = new ImageView(context);
        wallpaperImageView.setScaleType(ImageView.ScaleType.CENTER_CROP);
        wallpaperImageView.setVisibility(View.GONE);
        rootFrame.addView(wallpaperImageView, matchParent());

        wallpaperScrimView = new View(context);
        wallpaperScrimView.setBackgroundColor(Color.BLACK);
        wallpaperScrimView.setAlpha(0.55f);
        wallpaperScrimView.setVisibility(View.GONE);
        rootFrame.addView(wallpaperScrimView, matchParent());

        int pad = dp(context, tokens.spaceMdDp);
        int gap = dp(context, tokens.spaceSmDp);
        LinearLayout shell = new LinearLayout(context);
        shell.setOrientation(LinearLayout.VERTICAL);
        shell.setPadding(pad, gap, pad, gap);

        topTabsBar = new TopTabsBarView(context, assetCache, tabCallbacks);
        shell.addView(topTabsBar, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        LinearLayout centerRow = new LinearLayout(context);
        centerRow.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams centerLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f);
        centerLp.topMargin = gap;
        centerLp.bottomMargin = gap;
        centerRow.setLayoutParams(centerLp);

        mainCanvas = new FrameLayout(context);
        mainCanvas.setLayoutParams(new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.MATCH_PARENT, 1f));
        centerRow.addView(mainCanvas);

        rightSidebar = new LinearLayout(context);
        rightSidebar.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams sideLp = new LinearLayout.LayoutParams(
                dp(context, tokens.sidebarWidthDp), LinearLayout.LayoutParams.MATCH_PARENT);
        sideLp.leftMargin = dp(context, tokens.spaceMdDp);
        rightSidebar.setLayoutParams(sideLp);
        rightSidebar.setVisibility(View.GONE);
        centerRow.addView(rightSidebar);
        shell.addView(centerRow);

        bottomBar = new BottomStatusBarView(context, tokens, bottomCallbacks);
        shell.addView(bottomBar, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        rootFrame.addView(shell, matchParent());

        powerOverlay = new PowerOverlayView(context, assetCache);
        rootFrame.addView(powerOverlay, matchParent());
    }

    public void initInputOverlays(
            Context context,
            ThemeTokens tokens,
            RemoteInputSender sender,
            TouchpadOverlayView.Callbacks touchpadCallbacks,
            KeyboardOverlayView.Callbacks keyboardCallbacks) {
        int powerIdx = Math.max(0, rootFrame.indexOfChild(powerOverlay));
        touchpadOverlay = new TouchpadOverlayView(context, tokens, sender, touchpadCallbacks);
        keyboardOverlay = new KeyboardOverlayView(context, tokens, sender, keyboardCallbacks);
        rootFrame.addView(touchpadOverlay, powerIdx, matchParent());
        rootFrame.addView(keyboardOverlay, powerIdx + 1, matchParent());
    }

    static String resolveBackgroundAsset(String bgMode, String backgroundAsset) {
        if ("desktop_wallpaper".equals(bgMode)) {
            return "desktop_wallpaper.jpg";
        }
        if ("image".equals(bgMode)) {
            return backgroundAsset != null ? backgroundAsset.trim() : "";
        }
        return "";
    }

    public void updateBackgroundLayer(ProfileModel profile, int assetRevision) {
        if (profile == null) {
            return;
        }
        String bgColor = profile.backgroundColor != null ? profile.backgroundColor : "#111214";
        String bgMode = profile.backgroundMode != null ? profile.backgroundMode : "desktop_wallpaper";
        String assetName = resolveBackgroundAsset(bgMode, profile.backgroundAsset);

        String nextKey = bgMode + "|" + bgColor + "|" + assetName + "|" + profile.overlayOpacity;
        if (nextKey.equals(lastBackgroundKey) && assetRevision == lastAssetRevision) {
            return;
        }
        lastBackgroundKey = nextKey;
        lastAssetRevision = assetRevision;

        rootFrame.setBackgroundColor(ThemeTokens.safeColor(bgColor, "#111214"));
        boolean wantsImage = !assetName.isEmpty();
        if (wantsImage) {
            Bitmap bmp = assetCache.decodeBitmap(assetName);
            if (bmp != null) {
                wallpaperImageView.setImageBitmap(bmp);
                wallpaperImageView.setVisibility(View.VISIBLE);
                wallpaperScrimView.setAlpha(profile.overlayOpacity);
                wallpaperScrimView.setVisibility(View.VISIBLE);
                return;
            }
        }
        wallpaperImageView.setImageDrawable(null);
        wallpaperImageView.setVisibility(View.GONE);
        wallpaperScrimView.setVisibility(View.GONE);
    }

    private static FrameLayout.LayoutParams matchParent() {
        return new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT);
    }

    private static int dp(Context context, float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
