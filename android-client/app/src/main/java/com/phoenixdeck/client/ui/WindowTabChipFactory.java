package com.phoenixdeck.client.ui;

import android.animation.ObjectAnimator;
import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.PorterDuff;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.os.Build;
import android.text.TextUtils;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.model.OpenWindowModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.util.Locale;

/**
 * Builds open-window tab chips with app icon, optional audio mute icon, and wobble-close control.
 */
final class WindowTabChipFactory {

    private WindowTabChipFactory() {}

    static LinearLayout createChip(
            Context context,
            OpenWindowModel win,
            boolean includeTitle,
            boolean armedForClose,
            int index,
            ThemeTokens tokens,
            AssetCache assetCache,
            View.OnClickListener onTap,
            View.OnLongClickListener onLongPress,
            View.OnClickListener onCloseClick,
            View.OnClickListener onMuteClick) {
        int tabMinH = dp(context, tokens.minTouchTargetDp);
        int padH = dp(context, tokens.spaceMdDp);
        int padV = dp(context, tokens.spaceSmDp);
        int iconPx = dp(context, tokens.iconSizeDp);
        int gapPx = dp(context, tokens.spaceSmDp);

        LinearLayout tab = new LinearLayout(context);
        tab.setOrientation(LinearLayout.HORIZONTAL);
        tab.setGravity(Gravity.CENTER_VERTICAL);
        tab.setMinimumHeight(tabMinH);
        tab.setPadding(padH, padV, padH, padV);
        tab.setBackground(new SquircleDrawable(
                win.isActive ? tokens.tabActiveSurfaceColor : tokens.barSurfaceColor,
                armedForClose ? tokens.dangerBorderColor : tokens.borderColor,
                dp(context, tokens.radiusSmDp),
                dp(context, tokens.borderWidthDp),
                tokens.cornerShape));
        tab.setOnClickListener(v -> {
            Haptics.tap(v);
            onTap.onClick(v);
        });
        tab.setOnLongClickListener(v -> {
            Haptics.heavy(v);
            return onLongPress.onLongClick(v);
        });

        Bitmap iconBmp = !win.iconAsset.isEmpty() ? assetCache.decodeIconBitmap(win.iconAsset) : null;
        if (iconBmp != null) {
            ImageView iconView = new ImageView(context);
            iconView.setImageBitmap(iconBmp);
            iconView.setScaleType(ImageView.ScaleType.FIT_CENTER);
            LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(iconPx, iconPx);
            iconLp.rightMargin = gapPx;
            iconView.setLayoutParams(iconLp);
            tab.addView(iconView);
        }

        int tabTextColor = win.isActive ? tokens.tabActiveTextColor : tokens.textMutedColor;
        TextView textView = new TextView(context);
        textView.setText(formatTabLabel(win, includeTitle));
        textView.setSingleLine(true);
        textView.setEllipsize(TextUtils.TruncateAt.END);
        textView.setMaxWidth(dp(context, 185));
        textView.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textBodySp);
        textView.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        textView.setTextColor(tabTextColor);
        tab.addView(textView);

        if (armedForClose) {
            tab.addView(buildBadgeIcon(context, R.drawable.ic_lucide_close, tabTextColor, gapPx, onCloseClick));
            ObjectAnimator anim = ObjectAnimator.ofFloat(tab, "rotation", -1.4f, 1.4f);
            anim.setDuration(110L);
            anim.setRepeatMode(ValueAnimator.REVERSE);
            anim.setRepeatCount(ValueAnimator.INFINITE);
            anim.start();
            tab.setTag(anim);
        } else if (win.hasAudio) {
            int resId = win.audioMuted ? R.drawable.ic_lucide_volume_off : R.drawable.ic_lucide_volume;
            tab.addView(buildBadgeIcon(context, resId, tabTextColor, gapPx, onMuteClick));
        }

        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, tabMinH);
        if (index > 0) lp.leftMargin = gapPx;
        tab.setLayoutParams(lp);
        return tab;
    }

    @SuppressWarnings("deprecation")
    private static ImageView buildBadgeIcon(
            Context context, int resId, int tintColor, int leftMarginPx, View.OnClickListener onClick) {
        ImageView badge = new ImageView(context);
        int size = dp(context, 28);
        int pad = dp(context, 5);
        badge.setPadding(pad, pad, pad, pad);
        badge.setScaleType(ImageView.ScaleType.FIT_CENTER);
        badge.setClickable(true);
        badge.setOnClickListener(v -> {
            Haptics.tap(v);
            onClick.onClick(v);
        });
        Drawable d = Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP
                ? context.getDrawable(resId)
                : context.getResources().getDrawable(resId);
        if (d != null) {
            Drawable m = d.mutate();
            m.setColorFilter(tintColor, PorterDuff.Mode.SRC_IN);
            badge.setImageDrawable(m);
        }
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(size, size);
        lp.leftMargin = leftMarginPx;
        badge.setLayoutParams(lp);
        return badge;
    }

    static String formatTabLabel(OpenWindowModel win, boolean includeTitle) {
        String base = win.exeName;
        if (base.toLowerCase(Locale.US).endsWith(".exe")) base = base.substring(0, base.length() - 4);
        String lower = base.toLowerCase(Locale.US);
        if ("windowsterminal".equals(lower)) base = "Terminal";
        else if ("code".equals(lower)) base = "VS Code";
        else if ("msedge".equals(lower)) base = "Edge";
        else if ("powershell".equals(lower) || "pwsh".equals(lower)) base = "PowerShell";
        else if (!base.isEmpty()) base = Character.toUpperCase(base.charAt(0)) + base.substring(1);

        if (includeTitle && win.title != null && !win.title.trim().isEmpty()) {
            String t = win.title.trim();
            if (t.length() > 14) t = t.substring(0, 14) + "…";
            return base + " · " + t;
        }
        return base;
    }

    private static int dp(Context context, float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
