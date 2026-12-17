package com.phoenixdeck.client.ui;

import android.content.Context;
import android.view.View;
import android.widget.LinearLayout;

import com.phoenixdeck.client.model.DeckItemModel;
import com.phoenixdeck.client.model.ItemStateModel;
import com.phoenixdeck.client.model.ProfileModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.ui.DeckButtonFactory.ButtonBinding;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;

/**
 * Modular vertical control strip (compact icon-only Mute Mic, Mute Audio, Vertical Volume, Lock PC).
 */
public final class RightSidebarRenderer {

    private final Context context;
    private final LinearLayout container;
    private final AssetCache assetCache;
    private final DeckGridRenderer.Callbacks callbacks;

    private final List<ButtonBinding> buttonBindings = new ArrayList<>();
    private final List<SliderBinding> sliderBindings = new ArrayList<>();

    private String renderedKey = "";

    private static final class SliderBinding {
        final DeckItemModel item;
        final VerticalSliderView view;

        SliderBinding(DeckItemModel item, VerticalSliderView view) {
            this.item = item;
            this.view = view;
        }
    }

    public RightSidebarRenderer(
            Context context,
            LinearLayout container,
            AssetCache assetCache,
            DeckGridRenderer.Callbacks callbacks) {
        this.context = context;
        this.container = container;
        this.assetCache = assetCache;
        this.callbacks = callbacks;
    }

    public void render(
            ProfileModel profile,
            SystemAudioModel audio,
            Map<String, ItemStateModel> itemStates,
            ThemeTokens tokens,
            int assetRevision) {
        if (profile == null || !profile.sidebarVisible || profile.sidebarItems.isEmpty()) {
            container.setVisibility(View.GONE);
            renderedKey = "";
            return;
        }

        container.setVisibility(View.VISIBLE);
        String key = profile.id + "|" + tokens.accentColor + "|" + tokens.cornerShape
                + "|" + assetRevision + "|" + sidebarSignature(profile.sidebarItems);
        if (!key.equals(renderedKey)) {
            rebuild(profile, tokens);
            renderedKey = key;
        }
        updateLiveStates(audio, itemStates != null ? itemStates : Collections.emptyMap(), tokens);
    }

    private static String sidebarSignature(List<DeckItemModel> items) {
        StringBuilder sb = new StringBuilder();
        for (DeckItemModel item : items) {
            sb.append(item.id).append('|').append(item.type).append('|').append(item.label)
                    .append('|').append(item.iconName).append('|').append(item.iconAsset)
                    .append('|').append(item.showLabel).append(';');
        }
        return sb.toString();
    }

    private void rebuild(ProfileModel profile, ThemeTokens tokens) {
        buttonBindings.clear();
        sliderBindings.clear();
        container.removeAllViews();

        List<DeckItemModel> items = profile.sidebarItems;
        for (int i = 0; i < items.size(); i++) {
            DeckItemModel item = items.get(i);
            boolean isSlider = "slider".equals(item.type);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT,
                    0,
                    isSlider ? 2.6f : 1f);
            if (i > 0) {
                lp.topMargin = dp(tokens.spaceSmDp);
            }

            if (isSlider) {
                VerticalSliderView slider = new VerticalSliderView(context, tokens);
                slider.setLabel(item.label);
                slider.setOnValueChangeListener((value, isFinal) ->
                        callbacks.onSliderChanged(profile.id, item.id, value, isFinal));
                slider.setLayoutParams(lp);
                container.addView(slider);
                sliderBindings.add(new SliderBinding(item, slider));
            } else {
                ButtonBinding binding = DeckButtonFactory.create(
                        context, profile.id, item, tokens, assetCache, callbacks);
                binding.root.setLayoutParams(lp);
                container.addView(binding.root);
                buttonBindings.add(binding);
            }
        }
    }

    private void updateLiveStates(
            SystemAudioModel audio,
            Map<String, ItemStateModel> itemStates,
            ThemeTokens tokens) {
        for (ButtonBinding b : buttonBindings) {
            DeckButtonFactory.updateState(context, b, audio, itemStates.get(b.item.id), tokens, assetCache);
        }
        for (SliderBinding s : sliderBindings) {
            if ("master_volume".equals(s.item.control)) {
                s.view.setExternalState(audio.masterVolumePct, audio.masterMuted);
            }
        }
    }

    private int dp(float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
