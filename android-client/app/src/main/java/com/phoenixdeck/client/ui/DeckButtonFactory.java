package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Typeface;
import android.text.TextUtils;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.model.DeckItemModel;
import com.phoenixdeck.client.model.ItemStateModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Shared factory rendering modular squircle buttons (icon-only or icon + label).
 */
public final class DeckButtonFactory {

    /** Holds references to a rendered button tile for in-place state updates. */
    public static final class ButtonBinding {
        public final DeckItemModel item;
        public final FrameLayout root;
        public final ImageView iconView;
        public final TextView labelView;
        public final TextView subtitleView;

        ButtonBinding(
                DeckItemModel item, FrameLayout root, ImageView iconView,
                TextView labelView, TextView subtitleView) {
            this.item = item; this.root = root; this.iconView = iconView;
            this.labelView = labelView; this.subtitleView = subtitleView;
        }
    }

    private DeckButtonFactory() {}

    public static ButtonBinding create(
            Context context, String profileId, DeckItemModel item, ThemeTokens tokens,
            AssetCache assetCache, DeckGridRenderer.Callbacks callbacks) {
        FrameLayout tile = new FrameLayout(context);
        tile.setClickable(true);
        tile.setMinimumHeight(dp(context, tokens.minTouchTargetDp));
        int pad = dp(context, tokens.spaceSmDp);
        tile.setPadding(pad, pad, pad, pad);
        tile.setBackground(ButtonStateStyler.tileSelector(context, tokens));
        tile.setOnClickListener(v -> {
            Haptics.tap(v);
            callbacks.onButtonClick(profileId, item.id);
        });

        LinearLayout centerStack = new LinearLayout(context);
        centerStack.setOrientation(LinearLayout.VERTICAL);
        centerStack.setGravity(Gravity.CENTER);
        tile.addView(centerStack, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.CENTER));

        ImageView iconView = null;
        if (!item.iconName.isEmpty() || !item.iconAsset.isEmpty()) {
            iconView = new ImageView(context);
            int iconSize = dp(context, item.showLabel ? tokens.tileIconSizeDp : tokens.sidebarIconSizeDp);
            LinearLayout.LayoutParams iconLp = new LinearLayout.LayoutParams(iconSize, iconSize);
            if (item.showLabel) iconLp.bottomMargin = dp(context, tokens.spaceSmDp);
            iconView.setLayoutParams(iconLp);
            iconView.setScaleType(ImageView.ScaleType.FIT_CENTER);
            ButtonStateStyler.bindIconGraphic(
                    context, iconView, item.iconAsset, item.iconName, tokens.textPrimaryColor, assetCache);
            centerStack.addView(iconView);
        }

        TextView labelView = null;
        TextView subtitleView = null;
        if (item.showLabel || (item.iconName.isEmpty() && item.iconAsset.isEmpty())) {
            labelView = createLabelView(context, item, tokens);
            centerStack.addView(labelView);
            subtitleView = createSubtitleView(context, tokens);
            tile.addView(subtitleView);
        }

        return new ButtonBinding(item, tile, iconView, labelView, subtitleView);
    }

    public static void updateState(
            Context context, ButtonBinding binding, SystemAudioModel audio,
            ItemStateModel itemState, ThemeTokens tokens, AssetCache assetCache) {
        ButtonStateStyler.updateState(context, binding, audio, itemState, tokens, assetCache);
    }

    private static TextView createLabelView(Context context, DeckItemModel item, ThemeTokens tokens) {
        TextView labelView = new TextView(context);
        labelView.setText(item.label);
        labelView.setTextColor(tokens.textPrimaryColor);
        labelView.setTextSize(
                TypedValue.COMPLEX_UNIT_SP, item.iconName.isEmpty() ? tokens.textBodySp : tokens.textCaptionSp);
        labelView.setTypeface(Typeface.SANS_SERIF, Typeface.BOLD);
        labelView.setGravity(Gravity.CENTER);
        labelView.setSingleLine(true);
        labelView.setEllipsize(TextUtils.TruncateAt.END);
        return labelView;
    }

    private static TextView createSubtitleView(Context context, ThemeTokens tokens) {
        TextView subtitleView = new TextView(context);
        subtitleView.setTextColor(tokens.textMutedColor);
        subtitleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textMicroSp);
        subtitleView.setTypeface(Typeface.SANS_SERIF, Typeface.NORMAL);
        subtitleView.setGravity(Gravity.CENTER);
        subtitleView.setSingleLine(true);
        subtitleView.setEllipsize(TextUtils.TruncateAt.END);
        subtitleView.setVisibility(View.GONE);
        FrameLayout.LayoutParams subLp = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL);
        subLp.bottomMargin = dp(context, tokens.spaceXsDp);
        subtitleView.setLayoutParams(subLp);
        return subtitleView;
    }

    private static int dp(Context context, float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
