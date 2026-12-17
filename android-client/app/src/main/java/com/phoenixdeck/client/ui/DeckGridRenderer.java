package com.phoenixdeck.client.ui;

import android.content.Context;
import android.view.View;
import android.widget.FrameLayout;

import com.phoenixdeck.client.model.DeckItemModel;
import com.phoenixdeck.client.model.DeckPageMath;
import com.phoenixdeck.client.model.ItemStateModel;
import com.phoenixdeck.client.model.ProfileModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.storage.AssetCache;
import com.phoenixdeck.client.storage.DeckPageStore;
import com.phoenixdeck.client.ui.DeckButtonFactory.ButtonBinding;
import com.phoenixdeck.client.ui.DeckTileBuilders.SliderBinding;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;

/**
 * Pure presentation renderer turning a {@link ProfileModel} into a paged squircle grid.
 */
public final class DeckGridRenderer {

    /** UI callbacks forwarded to the connection coordinator. */
    public interface Callbacks {
        void onButtonClick(String profileId, String itemId);
        void onSliderChanged(String profileId, String itemId, int value, boolean isFinal);
    }

    /** Notifies listeners whenever page count or current page changes. */
    public interface OnPageStateListener {
        void onPageStateChanged(int pageCount, int currentPage, ThemeTokens tokens);
    }

    private final Context context;
    private final FrameLayout container;
    private final AssetCache assetCache;
    private final DeckPageStore pageStore;
    private final Callbacks callbacks;
    private final SwipePageFrameLayout swipeFrame;
    private final GridPanelLayout gridLayout;
    private final List<ButtonBinding> buttonBindings = new ArrayList<>();
    private final List<SliderBinding> sliderBindings = new ArrayList<>();

    private OnPageStateListener pageStateListener;
    private String renderedProfileId;
    private ProfileModel renderedProfile;
    private String renderedThemeKey = "";
    private int currentPage = 0;
    private SystemAudioModel lastAudio = new SystemAudioModel(50, false, false);
    private Map<String, ItemStateModel> lastItemStates = Collections.emptyMap();
    private ThemeTokens lastTokens = ThemeTokens.fromProfile(null);
    private int lastAssetRevision = 0;

    public DeckGridRenderer(
            Context context, FrameLayout container, AssetCache assetCache, Callbacks callbacks) {
        this.context = context;
        this.container = container;
        this.assetCache = assetCache;
        this.pageStore = new DeckPageStore(context);
        this.callbacks = callbacks;

        this.gridLayout = new GridPanelLayout(context);
        this.swipeFrame = new SwipePageFrameLayout(context, delta -> selectPage(currentPage + delta));
        this.swipeFrame.addView(gridLayout, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
    }

    public void setOnPageStateListener(OnPageStateListener listener) {
        this.pageStateListener = listener;
    }

    public void render(
            ProfileModel profile, SystemAudioModel audio,
            Map<String, ItemStateModel> itemStates, ThemeTokens tokens, int assetRevision) {
        this.lastAudio = audio != null ? audio : new SystemAudioModel(50, false, false);
        this.lastItemStates = itemStates != null ? itemStates : Collections.emptyMap();
        this.lastTokens = tokens;
        this.lastAssetRevision = assetRevision;

        if (profile == null) {
            renderedProfile = null; renderedProfileId = null; renderedThemeKey = ""; currentPage = 0;
            buttonBindings.clear(); sliderBindings.clear();
            DeckGridSignature.showEmptyMessage(context, container, "Syncing profile...", tokens);
            if (pageStateListener != null) pageStateListener.onPageStateChanged(1, 0, tokens);
            return;
        }
        if (!profile.id.equals(renderedProfileId)) {
            currentPage = pageStore.getPage(profile.id);
        }
        int totalPages = DeckPageMath.pageCount(profile.items);
        currentPage = DeckPageMath.clampPage(currentPage, totalPages);

        String themeKey = DeckGridSignature.compute(profile, currentPage, tokens, assetRevision);
        if (renderedProfile != profile || !profile.id.equals(renderedProfileId) || !themeKey.equals(renderedThemeKey)) {
            rebuildGrid(profile, totalPages, tokens);
            renderedThemeKey = themeKey;
        }
        if (pageStateListener != null) {
            pageStateListener.onPageStateChanged(totalPages, currentPage, tokens);
        }
        updateLiveStates(this.lastAudio, this.lastItemStates, tokens);
    }

    public void selectPage(int requestedPage) {
        if (renderedProfile == null) {
            return;
        }
        int totalPages = DeckPageMath.pageCount(renderedProfile.items);
        int clamped = DeckPageMath.clampPage(requestedPage, totalPages);
        if (clamped == currentPage) {
            return;
        }
        currentPage = clamped;
        pageStore.savePage(renderedProfileId, currentPage);
        rebuildGrid(renderedProfile, totalPages, lastTokens);
        renderedThemeKey = DeckGridSignature.compute(renderedProfile, currentPage, lastTokens, lastAssetRevision);
        if (pageStateListener != null) {
            pageStateListener.onPageStateChanged(totalPages, currentPage, lastTokens);
        }
        updateLiveStates(lastAudio, lastItemStates, lastTokens);
    }

    private void rebuildGrid(ProfileModel profile, int totalPages, ThemeTokens tokens) {
        renderedProfile = profile;
        renderedProfileId = profile.id;
        buttonBindings.clear();
        sliderBindings.clear();

        if (container.getChildCount() != 1 || container.getChildAt(0) != swipeFrame) {
            container.removeAllViews();
            container.addView(swipeFrame, new FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
        }

        int gapPx = dp(Math.max(4, Math.min(profile.gapPx, 24)));
        swipeFrame.setSwipeEnabled(totalPages > 1);
        swipeFrame.setGridMetrics(profile.cols, gapPx);
        DeckGridSignature.configureGrid(gridLayout, profile, gapPx);

        for (DeckItemModel item : DeckPageMath.itemsForPage(profile.items, currentPage)) {
            View tile;
            if ("slider".equals(item.type)) {
                tile = DeckTileBuilders.buildSliderTile(context, profile.id, item, tokens, callbacks, sliderBindings);
            } else if ("telemetry".equals(item.type)) {
                tile = DeckTileBuilders.buildTelemetryTile(context, tokens);
            } else {
                ButtonBinding binding = DeckButtonFactory.create(
                        context, profile.id, item, tokens, assetCache, callbacks);
                buttonBindings.add(binding);
                tile = binding.root;
            }
            DeckGridSignature.addTile(gridLayout, tile, item);
        }
    }

    private void updateLiveStates(
            SystemAudioModel audio, Map<String, ItemStateModel> itemStates, ThemeTokens tokens) {
        for (ButtonBinding b : buttonBindings) {
            ButtonStateStyler.updateState(context, b, audio, itemStates.get(b.item.id), tokens, assetCache);
        }
        DeckTileBuilders.updateSliders(sliderBindings, audio);
    }

    private int dp(float value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
