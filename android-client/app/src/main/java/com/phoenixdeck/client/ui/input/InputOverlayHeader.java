package com.phoenixdeck.client.ui.input;

import android.content.Context;
import android.graphics.Color;
import android.graphics.PorterDuff;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.Gravity;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.ui.Haptics;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Shared top bar for Touchpad and Keyboard overlays (icon, title, action pills, and close).
 */
final class InputOverlayHeader {

    private InputOverlayHeader() {}

    static LinearLayout build(
            Context context,
            ThemeTokens tokens,
            float density,
            int iconRes,
            String titleText,
            Runnable onClose) {
        LinearLayout bar = new LinearLayout(context);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        bar.setGravity(Gravity.CENTER_VERTICAL);
        bar.setMinimumHeight(dp(40, density));

        ImageView icon = new ImageView(context);
        icon.setImageResource(iconRes);
        icon.setColorFilter(tokens.textPrimaryColor, PorterDuff.Mode.SRC_IN);
        LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(dp(20, density), dp(20, density));
        iconLp.rightMargin = dp(8, density);
        bar.addView(icon, iconLp);

        TextView title = new TextView(context);
        title.setText(titleText);
        title.setTextColor(tokens.textPrimaryColor);
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15f);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        bar.addView(title, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

        ImageView closeBtn = new ImageView(context);
        closeBtn.setImageResource(R.drawable.ic_lucide_close);
        closeBtn.setColorFilter(tokens.textPrimaryColor, PorterDuff.Mode.SRC_IN);
        closeBtn.setPadding(dp(8, density), dp(8, density), dp(8, density), dp(8, density));
        closeBtn.setBackground(pillBg(density, 10));
        closeBtn.setOnClickListener(v -> { Haptics.tap(v); onClose.run(); });
        LinearLayout.LayoutParams closeLp = new LinearLayout.LayoutParams(dp(38, density), dp(38, density));
        closeLp.leftMargin = dp(8, density);
        bar.addView(closeBtn, closeLp);
        return bar;
    }

    static LinearLayout addPillBeforeClose(
            LinearLayout bar, Context context, float density, int iconRes, String label, Runnable action) {
        LinearLayout pill = new LinearLayout(context);
        pill.setOrientation(LinearLayout.HORIZONTAL);
        pill.setGravity(Gravity.CENTER_VERTICAL);
        pill.setPadding(dp(11, density), dp(6, density), dp(11, density), dp(6, density));
        pill.setBackground(pillBg(density, 10));
        ImageView iv = new ImageView(context);
        iv.setImageResource(iconRes);
        iv.setColorFilter(Color.parseColor("#E4E4E7"), PorterDuff.Mode.SRC_IN);
        LinearLayout.LayoutParams ivLp = new LinearLayout.LayoutParams(dp(16, density), dp(16, density));
        ivLp.rightMargin = dp(6, density);
        pill.addView(iv, ivLp);
        TextView tv = new TextView(context);
        tv.setText(label);
        tv.setTextColor(Color.parseColor("#E4E4E7"));
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
        pill.addView(tv);
        pill.setOnClickListener(v -> { Haptics.tap(v); action.run(); });
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.leftMargin = dp(8, density);
        bar.addView(pill, bar.getChildCount() - 1, lp);
        return pill;
    }

    private static SquircleDrawable pillBg(float density, int radiusDp) {
        return new SquircleDrawable(
                Color.parseColor("#1D2129"), Color.parseColor("#303642"),
                dp(radiusDp, density), Math.max(1f, density), "squircle");
    }

    private static int dp(float v, float density) {
        return Math.round(v * density);
    }
}
