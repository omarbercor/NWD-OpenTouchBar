package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.PorterDuff;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.StateListDrawable;
import android.os.Build;
import android.view.View;
import android.widget.ImageView;

import com.phoenixdeck.client.R;
import com.phoenixdeck.client.model.DeckItemModel;
import com.phoenixdeck.client.model.ItemStateModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.ui.DeckButtonFactory.ButtonBinding;
import com.phoenixdeck.client.ui.theme.LucideIconRegistry;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Applies live state styling, tinted vector icons, and press selectors to deck button tiles.
 */
public final class ButtonStateStyler {

    private ButtonStateStyler() {}

    public static void updateState(
            Context context, ButtonBinding binding, SystemAudioModel audio,
            ItemStateModel itemState, ThemeTokens tokens, AssetCache assetCache) {
        DeckItemModel item = binding.item;
        boolean audioMuted = "audio".equals(item.actionKind)
                && (("master".equals(item.audioTarget) && audio.masterMuted)
                || ("mic".equals(item.audioTarget) && audio.micMuted));
        String effectiveState = audioMuted
                ? "danger"
                : (itemState != null ? itemState.state : "normal");
        if ("hidden".equals(effectiveState)) {
            binding.root.setVisibility(View.INVISIBLE);
            binding.root.setEnabled(false);
            binding.root.setClickable(false);
            return;
        }
        boolean isDisabled = "disabled".equals(effectiveState);
        if (binding.root.getVisibility() != View.VISIBLE) {
            binding.root.setVisibility(View.VISIBLE);
        }
        binding.root.setEnabled(!isDisabled);
        binding.root.setClickable(!isDisabled);
        binding.root.setAlpha(isDisabled ? 0.34f : 1.0f);

        float radiusPx = dp(context, tokens.radiusMdDp);
        float strokePx = dp(context, tokens.borderWidthDp);
        if (isDisabled) {
            binding.root.setBackground(new SquircleDrawable(
                    tokens.barSurfaceColor, tokens.borderColor, radiusPx, strokePx, tokens.cornerShape));
        } else if ("danger".equals(effectiveState)) {
            binding.root.setBackground(new SquircleDrawable(
                    tokens.dangerFillColor, tokens.dangerBorderColor, radiusPx, strokePx, tokens.cornerShape));
        } else if ("active".equals(effectiveState)) {
            binding.root.setBackground(new SquircleDrawable(
                    tokens.activeSurfaceColor, tokens.accentColor, radiusPx, strokePx, tokens.cornerShape));
        } else if ("subtle_active".equals(effectiveState)) {
            binding.root.setBackground(new SquircleDrawable(
                    tokens.subtleActiveSurfaceColor, tokens.borderColor, radiusPx, strokePx, tokens.cornerShape));
        } else {
            binding.root.setBackground(tileSelector(context, tokens));
        }

        int primaryTint = isDisabled
                ? tokens.textMutedColor
                : ("active".equals(effectiveState) ? tokens.activeTextColor : tokens.textPrimaryColor);
        if (binding.iconView != null) {
            if (itemState != null && !itemState.iconOverride.isEmpty()) {
                bindIconGraphic(context, binding.iconView, "", itemState.iconOverride, primaryTint, assetCache);
            } else if (("danger".equals(effectiveState) || "active".equals(effectiveState))
                    && !item.iconActiveName.isEmpty()) {
                bindIconGraphic(context, binding.iconView, "", item.iconActiveName, primaryTint, assetCache);
            } else {
                bindIconGraphic(context, binding.iconView, item.iconAsset, item.iconName, primaryTint, assetCache);
            }
        }

        if (binding.labelView != null) {
            binding.labelView.setText(item.label);
            binding.labelView.setTextColor(primaryTint);
        }

        if (binding.subtitleView != null) {
            String subtitle = itemState != null ? itemState.subtitle : "";
            if (!subtitle.isEmpty()) {
                binding.subtitleView.setText(subtitle);
                binding.subtitleView.setTextColor(
                        "active".equals(effectiveState) ? tokens.activeTextColor : tokens.textMutedColor);
                binding.subtitleView.setVisibility(View.VISIBLE);
            } else {
                binding.subtitleView.setText("");
                binding.subtitleView.setVisibility(View.GONE);
            }
        }
    }

    @SuppressWarnings("deprecation")
    static void bindIconGraphic(
            Context context, ImageView view, String iconAsset,
            String glyphName, int tintColor, AssetCache assetCache) {
        if (iconAsset != null && !iconAsset.isEmpty() && assetCache != null) {
            if (iconAsset.startsWith("appicon_")) {
                Bitmap appBmp = assetCache.decodeIconBitmap(iconAsset);
                if (appBmp != null) {
                    view.clearColorFilter();
                    view.setImageBitmap(appBmp);
                    return;
                }
            }
            Bitmap bmp = assetCache.decodeBitmap(iconAsset);
            if (bmp != null) {
                view.setImageBitmap(bmp);
                view.setColorFilter(tintColor, PorterDuff.Mode.SRC_IN);
                return;
            }
        }
        int resId = LucideIconRegistry.getDrawableRes(glyphName);
        if (resId == 0) resId = R.drawable.ic_lucide_circle;
        Drawable iconDrawable = Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP
                ? context.getDrawable(resId)
                : context.getResources().getDrawable(resId);
        view.clearColorFilter();
        if (iconDrawable != null) {
            Drawable mutated = iconDrawable.mutate();
            mutated.setColorFilter(tintColor, PorterDuff.Mode.SRC_IN);
            view.setImageDrawable(mutated);
        }
    }

    static StateListDrawable tileSelector(Context context, ThemeTokens tokens) {
        float radiusPx = dp(context, tokens.radiusMdDp);
        float strokePx = dp(context, tokens.borderWidthDp);
        StateListDrawable states = new StateListDrawable();
        states.addState(new int[] {android.R.attr.state_pressed}, new SquircleDrawable(
                tokens.surfacePressedColor, tokens.accentColor, radiusPx, strokePx, tokens.cornerShape));
        states.addState(new int[0], new SquircleDrawable(
                tokens.surfaceColor, tokens.borderColor, radiusPx, strokePx, tokens.cornerShape));
        return states;
    }

    private static int dp(Context context, float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
