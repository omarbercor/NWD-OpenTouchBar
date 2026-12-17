package com.phoenixdeck.client.ui;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.os.Build;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.SeekBar;
import android.widget.TextView;

import com.phoenixdeck.client.model.DeckItemModel;
import com.phoenixdeck.client.model.SystemAudioModel;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.util.List;

/**
 * Tile builders for non-button grid items (sliders and telemetry cards).
 */
final class DeckTileBuilders {

    static final class SliderBinding {
        final DeckItemModel item;
        final TextView labelView;
        final SeekBar seekBar;
        boolean dragging;

        SliderBinding(DeckItemModel item, TextView labelView, SeekBar seekBar) {
            this.item = item;
            this.labelView = labelView;
            this.seekBar = seekBar;
        }
    }

    private DeckTileBuilders() {}

    static View buildSliderTile(
            Context context,
            String profileId,
            DeckItemModel item,
            ThemeTokens tokens,
            DeckGridRenderer.Callbacks callbacks,
            List<SliderBinding> outBindings) {
        LinearLayout card = new LinearLayout(context);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setGravity(Gravity.CENTER_VERTICAL);
        card.setPadding(dp(context, 16), dp(context, 10), dp(context, 16), dp(context, 10));
        card.setBackground(new SquircleDrawable(
                tokens.surfaceColor, tokens.borderColor,
                dp(context, tokens.radiusMdDp), dp(context, tokens.borderWidthDp), tokens.cornerShape));

        TextView label = new TextView(context);
        label.setText(item.label);
        label.setTextColor(tokens.textPrimaryColor);
        label.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textCaptionSp);
        label.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        card.addView(label);

        SeekBar seekBar = new SeekBar(context);
        seekBar.setMax(Math.max(1, item.max - item.min));
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            ColorStateList tint = ColorStateList.valueOf(tokens.accentColor);
            seekBar.setProgressTintList(tint);
            seekBar.setThumbTintList(tint);
        }
        LinearLayout.LayoutParams sbLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        sbLp.topMargin = dp(context, 4);
        seekBar.setLayoutParams(sbLp);

        SliderBinding binding = new SliderBinding(item, label, seekBar);
        seekBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar sb, int progress, boolean fromUser) {
                int val = item.min + progress;
                label.setText(item.label + " · " + val + "%");
                if (fromUser) callbacks.onSliderChanged(profileId, item.id, val, false);
            }
            @Override public void onStartTrackingTouch(SeekBar sb) { binding.dragging = true; }
            @Override public void onStopTrackingTouch(SeekBar sb) {
                binding.dragging = false;
                callbacks.onSliderChanged(profileId, item.id, item.min + sb.getProgress(), true);
            }
        });
        card.addView(seekBar);
        outBindings.add(binding);
        return card;
    }

    static View buildTelemetryTile(Context context, ThemeTokens tokens) {
        TextView tile = new TextView(context);
        tile.setText("TELEMETRY");
        tile.setTextColor(tokens.textMutedColor);
        tile.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textCaptionSp);
        tile.setTypeface(Typeface.MONOSPACE);
        tile.setGravity(Gravity.CENTER);
        tile.setBackground(new SquircleDrawable(
                tokens.barSurfaceColor, tokens.borderColor,
                dp(context, tokens.radiusMdDp), dp(context, tokens.borderWidthDp), tokens.cornerShape));
        return tile;
    }

    static void updateSliders(List<SliderBinding> bindings, SystemAudioModel audio) {
        for (SliderBinding s : bindings) {
            if ("master_volume".equals(s.item.control) && !s.dragging) {
                int progress = Math.max(0, Math.min(audio.masterVolumePct - s.item.min, s.seekBar.getMax()));
                s.seekBar.setProgress(progress);
                String muteTag = audio.masterMuted ? " (MUTED)" : "";
                s.labelView.setText(s.item.label + " · " + audio.masterVolumePct + "%" + muteTag);
            }
        }
    }

    private static int dp(Context context, float v) {
        return Math.round(v * context.getResources().getDisplayMetrics().density);
    }
}
