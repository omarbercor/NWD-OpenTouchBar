package com.phoenixdeck.client.ui.input;

import android.content.Context;
import android.graphics.Color;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.widget.FrameLayout;
import android.widget.TextView;

import com.phoenixdeck.client.ui.Haptics;
import com.phoenixdeck.client.ui.theme.SquircleDrawable;
import com.phoenixdeck.client.ui.theme.ThemeTokens;

/**
 * Multitouch trackpad surface with 60Hz delta coalescing, taps, 2-finger scroll, and drag-hold.
 */
final class TouchpadGestureSurface extends FrameLayout {

    private static final long COALESCE_MS = 16L;

    private final RemoteInputSender sender;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final float[] moveRem = new float[2];
    private final float[] scrollRem = new float[2];
    private final float density;

    private int pendingMoveX, pendingMoveY, pendingScrollX, pendingScrollY;
    private boolean moveScheduled, scrollScheduled;
    private int activePointerId = MotionEvent.INVALID_POINTER_ID;
    private float downX, downY, lastX, lastY, twoLastX, twoLastY;
    private long downTimeMs, lastTapUpMs, twoFingerDownMs;
    private int maxPointers;
    private boolean movedBeyondSlop, twoFingerMoved, doubleTapCandidate, doubleTapDragging;

    TouchpadGestureSurface(Context context, ThemeTokens tokens, RemoteInputSender sender) {
        super(context);
        this.sender = sender;
        this.density = context.getResources().getDisplayMetrics().density;

        TextView hint = new TextView(context);
        hint.setText("1 dedo: mover / clic  ·  2 dedos: scroll / clic derecho  ·  doble toque: arrastrar");
        hint.setTextColor(Color.parseColor("#6B7280"));
        hint.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
        hint.setGravity(Gravity.CENTER);
        LayoutParams lp = new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER);
        lp.leftMargin = Math.round(16 * density);
        lp.rightMargin = Math.round(16 * density);
        addView(hint, lp);
        applyTheme(tokens);
    }

    void applyTheme(ThemeTokens tokens) {
        setBackground(new SquircleDrawable(
                Color.parseColor("#14171D"), Color.parseColor("#2A2F3A"),
                Math.round(tokens.radiusMdDp * density), Math.max(1f, density), tokens.cornerShape));
    }

    void cancelActiveGesture() {
        flushMove();
        flushScroll();
        if (doubleTapDragging) {
            doubleTapDragging = false;
            sender.sendMouseButton("left", "up");
        }
        activePointerId = MotionEvent.INVALID_POINTER_ID;
        doubleTapCandidate = false;
    }

    @Override
    public boolean onTouchEvent(MotionEvent ev) {
        long now = ev.getEventTime();
        switch (ev.getActionMasked()) {
            case MotionEvent.ACTION_DOWN: handleDown(ev, now); return true;
            case MotionEvent.ACTION_POINTER_DOWN: handlePointerDown(ev, now); return true;
            case MotionEvent.ACTION_MOVE: handleMove(ev); return true;
            case MotionEvent.ACTION_POINTER_UP: handlePointerUp(ev, now); return true;
            case MotionEvent.ACTION_UP: handleUp(now); return true;
            case MotionEvent.ACTION_CANCEL: cancelActiveGesture(); return true;
            default: return super.onTouchEvent(ev);
        }
    }

    private void handleDown(MotionEvent ev, long now) {
        activePointerId = ev.getPointerId(0);
        downX = lastX = ev.getX(0);
        downY = lastY = ev.getY(0);
        downTimeMs = now;
        maxPointers = 1;
        movedBeyondSlop = false;
        twoFingerMoved = false;
        doubleTapDragging = false;
        doubleTapCandidate = (now - lastTapUpMs) <= TouchpadMath.DOUBLE_TAP_WINDOW_MS;
        moveRem[0] = moveRem[1] = scrollRem[0] = scrollRem[1] = 0f;
    }

    private void handlePointerDown(MotionEvent ev, long now) {
        maxPointers = Math.max(maxPointers, ev.getPointerCount());
        doubleTapCandidate = false;
        if (ev.getPointerCount() == 2) {
            twoFingerDownMs = now;
            twoLastX = 0.5f * (ev.getX(0) + ev.getX(1));
            twoLastY = 0.5f * (ev.getY(0) + ev.getY(1));
            twoFingerMoved = false;
        }
    }

    private void handleMove(MotionEvent ev) {
        if (ev.getPointerCount() >= 2) {
            float midX = 0.5f * (ev.getX(0) + ev.getX(1));
            float midY = 0.5f * (ev.getY(0) + ev.getY(1));
            float dx = midX - twoLastX;
            float dy = midY - twoLastY;
            twoLastX = midX;
            twoLastY = midY;
            if (TouchpadMath.pxToDp((float) Math.hypot(dx, dy), density) > 2f) twoFingerMoved = true;
            int[] ticks = TouchpadMath.scaleScroll(dx, dy, density, scrollRem);
            if (ticks[0] != 0 || ticks[1] != 0) queueScroll(ticks[0], ticks[1]);
            return;
        }
        int idx = ev.findPointerIndex(activePointerId);
        if (idx < 0 || maxPointers > 1) return;
        float x = ev.getX(idx);
        float y = ev.getY(idx);
        if (!movedBeyondSlop) {
            float distDp = TouchpadMath.pxToDp((float) Math.hypot(x - downX, y - downY), density);
            if (distDp > TouchpadMath.TAP_SLOP_DP) {
                movedBeyondSlop = true;
                if (doubleTapCandidate && !doubleTapDragging) {
                    doubleTapDragging = true;
                    sender.sendMouseButton("left", "down");
                    Haptics.tap(this);
                }
            }
        }
        int[] delta = TouchpadMath.scaleMove(x - lastX, y - lastY, density, moveRem);
        lastX = x;
        lastY = y;
        if (delta[0] != 0 || delta[1] != 0) queueMove(delta[0], delta[1]);
    }

    private void handlePointerUp(MotionEvent ev, long now) {
        if (ev.getPointerCount() == 2 && !twoFingerMoved && (now - twoFingerDownMs) <= TouchpadMath.TWO_FINGER_TAP_MAX_MS) {
            flushScroll();
            Haptics.tap(this);
            sender.sendMouseButton("right", "tap");
        }
        int leavingIdx = ev.getActionIndex();
        int leavingId = ev.getPointerId(leavingIdx);
        if (leavingId == activePointerId && ev.getPointerCount() > 1) {
            int nextIdx = leavingIdx == 0 ? 1 : 0;
            activePointerId = ev.getPointerId(nextIdx);
            lastX = ev.getX(nextIdx);
            lastY = ev.getY(nextIdx);
        }
    }

    private void handleUp(long now) {
        flushMove();
        flushScroll();
        if (doubleTapDragging) {
            doubleTapDragging = false;
            sender.sendMouseButton("left", "up");
        } else if (maxPointers == 1 && !movedBeyondSlop && (now - downTimeMs) <= TouchpadMath.TAP_MAX_MS) {
            Haptics.tap(this);
            sender.sendMouseButton("left", "tap");
            lastTapUpMs = now;
        }
        activePointerId = MotionEvent.INVALID_POINTER_ID;
        doubleTapCandidate = false;
    }

    private void queueMove(int dx, int dy) {
        pendingMoveX += dx;
        pendingMoveY += dy;
        if (!moveScheduled) {
            moveScheduled = true;
            handler.postDelayed(this::flushMove, COALESCE_MS);
        }
    }

    private void queueScroll(int dx, int dy) {
        pendingScrollX += dx;
        pendingScrollY += dy;
        if (!scrollScheduled) {
            scrollScheduled = true;
            handler.postDelayed(this::flushScroll, COALESCE_MS);
        }
    }

    private void flushMove() {
        moveScheduled = false;
        if (pendingMoveX != 0 || pendingMoveY != 0) {
            sender.sendMouseMove(pendingMoveX, pendingMoveY);
            pendingMoveX = pendingMoveY = 0;
        }
    }

    private void flushScroll() {
        scrollScheduled = false;
        if (pendingScrollX != 0 || pendingScrollY != 0) {
            sender.sendMouseScroll(pendingScrollX, pendingScrollY);
            pendingScrollX = pendingScrollY = 0;
        }
    }
}
