package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.PorterDuff;
import android.graphics.drawable.Drawable;
import android.os.Build;
import android.text.TextUtils;
import android.util.TypedValue;
import android.view.Gravity;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.model.MediaStateModel;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Renders the bottom-bar static media title paired with official Lucide play/pause icons.
 */
final class BottomBarMediaSlot extends LinearLayout {

    private final ImageView iconView;
    private final TextView titleView;
    private String lastIconKey = "";
    private String lastTitle = "";

    BottomBarMediaSlot(Context context, ThemeTokens tokens) {
        super(context);
        setOrientation(HORIZONTAL);
        setGravity(Gravity.CENTER_VERTICAL);
        setVisibility(INVISIBLE);

        iconView = new ImageView(context);
        int iconPx = dp(14);
        LayoutParams iconLp = new LayoutParams(iconPx, iconPx);
        iconLp.rightMargin = dp(5);
        iconView.setLayoutParams(iconLp);
        iconView.setScaleType(ImageView.ScaleType.FIT_CENTER);
        addView(iconView);

        titleView = new TextView(context);
        titleView.setSingleLine(true);
        titleView.setEllipsize(TextUtils.TruncateAt.END);
        titleView.setGravity(Gravity.CENTER_VERTICAL);
        titleView.setTextColor(tokens.textMutedColor);
        titleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textCaptionSp);
        addView(titleView, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT));
    }

    void render(MediaStateModel mediaState, ThemeTokens tokens) {
        String text = TelemetryLevelStyle.formatMediaMarquee(mediaState);
        titleView.setTextColor(tokens.textMutedColor);
        if (text.isEmpty()) {
            if (!lastTitle.isEmpty()) {
                lastTitle = "";
                titleView.setText("");
            }
            setVisibility(INVISIBLE);
            return;
        }
        setVisibility(VISIBLE);
        String icon = TelemetryLevelStyle.mediaIconKey(mediaState);
        String key = icon + "|" + tokens.textMutedColor;
        if (!key.equals(lastIconKey)) {
            lastIconKey = key;
            int resId = "play".equals(icon) ? R.drawable.ic_lucide_play : R.drawable.ic_lucide_pause;
            applyTint(iconView, resId, tokens.textMutedColor);
        }
        if (!text.equals(lastTitle)) {
            lastTitle = text;
            titleView.setText(text);
        }
    }

    @SuppressWarnings("deprecation")
    static void applyTint(ImageView view, int resId, int tintColor) {
        Drawable d = Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP
                ? view.getContext().getDrawable(resId)
                : view.getContext().getResources().getDrawable(resId);
        if (d != null) {
            Drawable mutated = d.mutate();
            mutated.setColorFilter(tintColor, PorterDuff.Mode.SRC_IN);
            view.setImageDrawable(mutated);
        }
    }

    private int dp(float v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }
}
