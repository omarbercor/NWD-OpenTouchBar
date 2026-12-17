package com.phoenixdeck.client.ui;

import android.content.Context;
import android.graphics.Typeface;
import android.text.TextPaint;
import android.util.TypedValue;
import android.view.Gravity;
import android.widget.LinearLayout;
import android.widget.TextView;

import com.phoenixdeck.client.model.TelemetrySnapshot;
import com.phoenixdeck.client.ui.TelemetryLevelStyle.Severity;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Fixed-width CPU, RAM, and GPU telemetry strip measured with bold monospace TextPaint.
 */
public final class TelemetryStripView extends LinearLayout {

    private final TextView cpuView;
    private final TextView ramView;
    private final TextView gpuView;

    public TelemetryStripView(Context context, ThemeTokens tokens) {
        super(context);
        setOrientation(HORIZONTAL);
        setGravity(Gravity.CENTER_VERTICAL);

        int marginPx = dp(tokens.spaceMdDp);
        cpuView = createFixedMetricView(context, tokens, "CPU 100%", marginPx);
        cpuView.setText(TelemetryLevelStyle.formatPercentMetric("CPU", null));
        addView(cpuView);

        ramView = createFixedMetricView(context, tokens, "RAM 100%", marginPx);
        ramView.setText(TelemetryLevelStyle.formatPercentMetric("RAM", null));
        addView(ramView);

        gpuView = createFixedMetricView(context, tokens, "GPU 100°C", marginPx);
        gpuView.setText(TelemetryLevelStyle.formatTempMetric("GPU", null));
        addView(gpuView);
    }

    public void render(TelemetrySnapshot telemetry, ThemeTokens tokens) {
        String cpuText = TelemetryLevelStyle.formatPercentMetric(
                "CPU", telemetry != null ? telemetry.cpuPct : null);
        String ramText = TelemetryLevelStyle.formatPercentMetric(
                "RAM", telemetry != null ? telemetry.ramPct : null);
        String gpuText = TelemetryLevelStyle.formatTempMetric(
                "GPU", telemetry != null ? telemetry.gpuTempC : null);

        Severity cpuSev = TelemetryLevelStyle.parseSeverity(telemetry != null ? telemetry.cpuLevel : null);
        Severity ramSev = TelemetryLevelStyle.parseSeverity(telemetry != null ? telemetry.ramLevel : null);
        Severity gpuSev = TelemetryLevelStyle.parseSeverity(telemetry != null ? telemetry.gpuTempLevel : null);

        renderMetricView(cpuView, cpuText, cpuSev, tokens);
        renderMetricView(ramView, ramText, ramSev, tokens);
        renderMetricView(gpuView, gpuText, gpuSev, tokens);
    }

    private TextView createFixedMetricView(
            Context context,
            ThemeTokens tokens,
            String maxSample,
            int rightMarginPx) {
        TextView tv = new TextView(context);
        tv.setSingleLine(true);
        tv.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
        tv.setTextColor(tokens.textMutedColor);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, tokens.textCaptionSp);
        tv.setTypeface(Typeface.MONOSPACE);

        TextPaint measurePaint = new TextPaint();
        measurePaint.setTextSize(tv.getTextSize());
        measurePaint.setTypeface(Typeface.create(Typeface.MONOSPACE, Typeface.BOLD));
        int fixedWidthPx = (int) Math.ceil(measurePaint.measureText(maxSample)) + dp(4);
        tv.setWidth(fixedWidthPx);

        LayoutParams lp = new LayoutParams(fixedWidthPx, LayoutParams.WRAP_CONTENT);
        lp.rightMargin = rightMarginPx;
        tv.setLayoutParams(lp);
        return tv;
    }

    private static void renderMetricView(
            TextView view,
            String text,
            Severity severity,
            ThemeTokens tokens) {
        int color = tokens.textMutedColor;
        int style = Typeface.NORMAL;
        if (severity == Severity.WARN) {
            color = tokens.warningColor;
        } else if (severity == Severity.DANGER) {
            color = tokens.dangerBorderColor;
            style = Typeface.BOLD;
        }
        view.setTextColor(color);
        view.setTypeface(Typeface.MONOSPACE, style);
        view.setText(text);
    }

    private int dp(float v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }
}
