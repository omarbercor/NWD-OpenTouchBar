package com.phoenixdeck.client.ui.theme;

import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.drawable.Drawable;

/**
 * Draws Apple-style continuous corner curves ("squircle"), standard rounded, or sharp tiles.
 * Compatible with Android 4.4 (API 19)+ with zero external dependencies.
 */
public final class SquircleDrawable extends Drawable {

    private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private final RectF boundsF = new RectF();
    private final String shape;
    private final float radiusPx;
    private final float strokeWidthPx;

    public SquircleDrawable(
            int fillColor,
            int strokeColor,
            float radiusPx,
            float strokeWidthPx,
            String shape) {
        this.shape = shape != null ? shape : "squircle";
        this.radiusPx = Math.max(0f, radiusPx);
        this.strokeWidthPx = Math.max(0f, strokeWidthPx);

        fillPaint.setStyle(Paint.Style.FILL);
        fillPaint.setColor(fillColor);

        strokePaint.setStyle(Paint.Style.STROKE);
        strokePaint.setColor(strokeColor);
        strokePaint.setStrokeWidth(this.strokeWidthPx);
    }

    @Override
    protected void onBoundsChange(Rect bounds) {
        super.onBoundsChange(bounds);
        rebuildPath(bounds);
    }

    @Override
    public void draw(Canvas canvas) {
        if (path.isEmpty()) {
            rebuildPath(getBounds());
        }
        canvas.drawPath(path, fillPaint);
        if (strokeWidthPx > 0f) {
            canvas.drawPath(path, strokePaint);
        }
    }

    @Override
    public void setAlpha(int alpha) {
        fillPaint.setAlpha(alpha);
        strokePaint.setAlpha(alpha);
        invalidateSelf();
    }

    @Override
    public void setColorFilter(ColorFilter colorFilter) {
        fillPaint.setColorFilter(colorFilter);
        strokePaint.setColorFilter(colorFilter);
        invalidateSelf();
    }

    @Override
    @SuppressWarnings("deprecation")
    public int getOpacity() {
        return PixelFormat.TRANSLUCENT;
    }

    private void rebuildPath(Rect b) {
        path.reset();
        float inset = strokeWidthPx * 0.5f;
        boundsF.set(b.left + inset, b.top + inset, b.right - inset, b.bottom - inset);
        float w = boundsF.width();
        float h = boundsF.height();
        if (w <= 0f || h <= 0f) {
            return;
        }

        if ("sharp".equals(shape) || radiusPx <= 0f) {
            path.addRect(boundsF, Path.Direction.CW);
            return;
        }
        if ("rounded".equals(shape)) {
            float r = Math.min(radiusPx, Math.min(w, h) * 0.5f);
            path.addRoundRect(boundsF, r, r, Path.Direction.CW);
            return;
        }

        // Apple-style continuous corner curve (extended tangent span + smooth cubic Bezier).
        float l = boundsF.left;
        float t = boundsF.top;
        float r = boundsF.right;
        float bot = boundsF.bottom;
        float c = Math.min(radiusPx * 1.32f, Math.min(w, h) * 0.45f);
        float k = c * 0.24f;

        path.moveTo(l + c, t);
        path.lineTo(r - c, t);
        path.cubicTo(r - k, t, r, t + k, r, t + c);
        path.lineTo(r, bot - c);
        path.cubicTo(r, bot - k, r - k, bot, r - c, bot);
        path.lineTo(l + c, bot);
        path.cubicTo(l + k, bot, l, bot - k, l, bot - c);
        path.lineTo(l, t + c);
        path.cubicTo(l, t + k, l + k, t, l + c, t);
        path.close();
    }
}
