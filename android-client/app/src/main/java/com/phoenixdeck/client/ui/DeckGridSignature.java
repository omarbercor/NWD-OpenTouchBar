package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.TextView;

import com.phoenixdeck.client.model.DeckItemModel;
import com.phoenixdeck.client.model.ProfileModel;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Grid rebuild signature and tile layout placement helpers for {@link DeckGridRenderer}.
 */
final class DeckGridSignature {

    private DeckGridSignature() {}

    static String compute(ProfileModel profile, int currentPage, ThemeTokens tokens, int assetRevision) {
        StringBuilder sb = new StringBuilder();
        sb.append(tokens.accentColor).append('|').append(tokens.cornerShape).append('|')
                .append(assetRevision).append('|').append(currentPage).append('|')
                .append(profile.rows).append('x').append(profile.cols).append(':');
        for (DeckItemModel item : profile.items) {
            sb.append(item.id).append('|').append(item.page).append('|')
                    .append(item.row).append(',').append(item.col).append('|')
                    .append(item.rowSpan).append('x').append(item.colSpan).append('|')
                    .append(item.label).append('|').append(item.iconName).append('|')
                    .append(item.iconAsset).append('|').append(item.showLabel).append(';');
        }
        return sb.toString();
    }

    static void configureGrid(GridPanelLayout gridLayout, ProfileModel profile, int gapPx) {
        gridLayout.removeAllViews();
        gridLayout.configureGrid(profile.rows, profile.cols, gapPx);
    }

    static void addTile(GridPanelLayout gridLayout, View tile, DeckItemModel item) {
        gridLayout.addView(tile, new GridPanelLayout.GridCellParams(item));
    }

    static void showEmptyMessage(Context context, FrameLayout container, String message, ThemeTokens tokens) {
        container.removeAllViews();
        TextView empty = new TextView(context);
        empty.setText(message);
        empty.setTextColor(tokens.textMutedColor);
        empty.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        empty.setTypeface(Typeface.MONOSPACE);
        empty.setGravity(Gravity.CENTER);
        container.addView(empty, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
    }
}
