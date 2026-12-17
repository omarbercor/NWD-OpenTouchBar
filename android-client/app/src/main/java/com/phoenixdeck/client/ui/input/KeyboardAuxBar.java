package com.phoenixdeck.client.ui.input;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.Gravity;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.ui.Haptics;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Compact 2-row PC auxiliary key bar with sticky modifiers (tap = one-shot, long-press = lock)
 * and a collapsible Fn row (F1-F12, Home, End, PgUp, PgDn, Ins, PrtSc).
 */
final class KeyboardAuxBar extends LinearLayout {

    private enum ModState { OFF, ARMED, LOCKED }

    private static final String[][] PRIMARY_KEYS = {
            {"Esc", "Esc"}, {"Tab", "Tab"}, {"Ctrl", "*CTRL"}, {"Alt", "*ALT"},
            {"Win", "*WIN"}, {"Shift", "*SHIFT"}, {"Supr", "Delete"},
            {"\u2190", "Left"}, {"\u2191", "Up"}, {"\u2193", "Down"}, {"\u2192", "Right"},
            {"Fn", "*FN"}
    };

    private static final String[][] FN_KEYS = {
            {"F1", "F1"}, {"F2", "F2"}, {"F3", "F3"}, {"F4", "F4"},
            {"F5", "F5"}, {"F6", "F6"}, {"F7", "F7"}, {"F8", "F8"},
            {"F9", "F9"}, {"F10", "F10"}, {"F11", "F11"}, {"F12", "F12"},
            {"Home", "Home"}, {"End", "End"}, {"PgUp", "PgUp"}, {"PgDn", "PgDn"},
            {"Ins", "Insert"}, {"PrtSc", "PrintScreen"}
    };

    private final RemoteInputSender sender;
    private final Map<String, ModState> modifiers = new LinkedHashMap<>();
    private final Map<String, TextView> modButtons = new LinkedHashMap<>();
    private final List<TextView> normalButtons = new ArrayList<>();
    private final HorizontalScrollView fnScrollRow;
    private final float density;

    private TextView fnToggleBtn;
    private boolean fnVisible;
    private ThemeTokens currentTokens;

    KeyboardAuxBar(Context context, ThemeTokens tokens, RemoteInputSender sender) {
        super(context);
        this.sender = sender;
        this.currentTokens = tokens;
        this.density = context.getResources().getDisplayMetrics().density;
        setOrientation(VERTICAL);

        modifiers.put("Ctrl", ModState.OFF);
        modifiers.put("Alt", ModState.OFF);
        modifiers.put("Win", ModState.OFF);
        modifiers.put("Shift", ModState.OFF);

        addView(buildKeyRow(context, PRIMARY_KEYS, true));
        fnScrollRow = buildKeyRow(context, FN_KEYS, false);
        fnScrollRow.setVisibility(GONE);
        LayoutParams fnLp = new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT);
        fnLp.topMargin = dp(6);
        addView(fnScrollRow, fnLp);
        applyTheme(tokens);
    }

    boolean hasActiveModifiers() {
        for (ModState state : modifiers.values()) {
            if (state != ModState.OFF) return true;
        }
        return false;
    }

    List<String> consumeActiveModifiers() {
        List<String> active = new ArrayList<>();
        boolean clearedOneShot = false;
        for (Map.Entry<String, ModState> entry : modifiers.entrySet()) {
            if (entry.getValue() != ModState.OFF) {
                active.add(entry.getKey());
                if (entry.getValue() == ModState.ARMED) {
                    entry.setValue(ModState.OFF);
                    clearedOneShot = true;
                }
            }
        }
        if (clearedOneShot) refreshStyles();
        return active;
    }

    void clearModifiers() {
        for (String key : modifiers.keySet()) modifiers.put(key, ModState.OFF);
        fnVisible = false;
        fnScrollRow.setVisibility(GONE);
        refreshStyles();
    }

    void applyTheme(ThemeTokens tokens) {
        this.currentTokens = tokens;
        refreshStyles();
    }

    private HorizontalScrollView buildKeyRow(Context context, String[][] spec, boolean primary) {
        HorizontalScrollView scroll = new HorizontalScrollView(context);
        scroll.setHorizontalScrollBarEnabled(false);
        LinearLayout row = new LinearLayout(context);
        row.setOrientation(HORIZONTAL);
        for (int i = 0; i < spec.length; i++) {
            TextView keyBtn = buildKeyButton(context, spec[i][0], spec[i][1]);
            LayoutParams lp = new LayoutParams(LayoutParams.WRAP_CONTENT, dp(38));
            if (i > 0) lp.leftMargin = dp(6);
            row.addView(keyBtn, lp);
            if (!primary) normalButtons.add(keyBtn);
        }
        scroll.addView(row);
        return scroll;
    }

    private TextView buildKeyButton(Context context, String label, String code) {
        TextView btn = new TextView(context);
        btn.setText(label);
        btn.setMinWidth(dp(44));
        btn.setPadding(dp(11), 0, dp(11), 0);
        btn.setGravity(Gravity.CENTER);
        btn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
        btn.setTypeface(Typeface.DEFAULT_BOLD);

        if ("*FN".equals(code)) {
            fnToggleBtn = btn;
            btn.setOnClickListener(v -> {
                Haptics.tap(v);
                fnVisible = !fnVisible;
                fnScrollRow.setVisibility(fnVisible ? VISIBLE : GONE);
                refreshStyles();
            });
            return btn;
        }
        if (code.startsWith("*")) {
            modButtons.put(label, btn);
            btn.setOnClickListener(v -> { Haptics.tap(v); modifiers.put(label, modifiers.get(label) == ModState.OFF ? ModState.ARMED : ModState.OFF); refreshStyles(); });
            btn.setOnLongClickListener(v -> { Haptics.heavy(v); modifiers.put(label, modifiers.get(label) == ModState.LOCKED ? ModState.OFF : ModState.LOCKED); refreshStyles(); return true; });
            return btn;
        }
        normalButtons.add(btn);
        btn.setOnClickListener(v -> { Haptics.tap(v); sender.sendKeyInput(code, consumeActiveModifiers()); });
        return btn;
    }

    private void refreshStyles() {
        for (TextView btn : normalButtons) {
            styleChip(btn, Color.parseColor("#1C2028"), Color.parseColor("#323846"), Color.parseColor("#E4E4E7"));
        }
        for (Map.Entry<String, TextView> e : modButtons.entrySet()) {
            ModState st = modifiers.get(e.getKey());
            if (st == ModState.LOCKED) {
                styleChip(e.getValue(), currentTokens.activeSurfaceColor, currentTokens.accentColor, currentTokens.activeTextColor);
            } else if (st == ModState.ARMED) {
                styleChip(e.getValue(), Color.parseColor("#2A241E"), currentTokens.accentColor, currentTokens.accentColor);
            } else {
                styleChip(e.getValue(), Color.parseColor("#1C2028"), Color.parseColor("#323846"), Color.parseColor("#E4E4E7"));
            }
        }
        if (fnToggleBtn != null) {
            styleChip(
                    fnToggleBtn,
                    fnVisible ? currentTokens.activeSurfaceColor : Color.parseColor("#1C2028"),
                    fnVisible ? currentTokens.accentColor : Color.parseColor("#323846"),
                    fnVisible ? currentTokens.activeTextColor : Color.parseColor("#E4E4E7"));
        }
    }

    private void styleChip(TextView btn, int fill, int border, int textColor) {
        btn.setTextColor(textColor);
        btn.setBackground(new SquircleDrawable(fill, border, dp(9), Math.max(1f, density), currentTokens.cornerShape));
    }

    private int dp(float v) { return Math.round(v * density); }
}
