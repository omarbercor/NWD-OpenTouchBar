package com.phoenixdeck.client.ui;

import android.content.Context;
import android.view.MotionEvent;
import android.view.ViewConfiguration;
import android.widget.FrameLayout;

/**
 * Container intercepting horizontal swipes for page switches without blocking button taps or sliders.
 */
public final class SwipePageFrameLayout extends FrameLayout {

    public interface OnPageSwipeListener {
        void onPageDelta(int delta);
    }

    private final OnPageSwipeListener listener;
    private final int touchSlop;
    private boolean swipeEnabled;
    private int gridCols = 4;
    private int gridGapPx = 0;
    private float downX;
    private float downY;
    private boolean swiping;

    public SwipePageFrameLayout(Context context, OnPageSwipeListener listener) {
        super(context);
        this.listener = listener;
        this.touchSlop = ViewConfiguration.get(context).getScaledTouchSlop();
    }

    public void setSwipeEnabled(boolean swipeEnabled) {
        this.swipeEnabled = swipeEnabled;
    }

    public void setGridMetrics(int cols, int gapPx) {
        this.gridCols = Math.max(1, cols);
        this.gridGapPx = Math.max(0, gapPx);
    }

    /** Requires dragging at least 1.5x a single grid button width to trigger a page change. */
    public static float requiredSwipePx(int containerWidthPx, int cols, int gapPx) {
        int safeCols = Math.max(1, cols);
        float totalGap = Math.max(0, safeCols - 1) * Math.max(0, gapPx);
        float buttonWidth = Math.max(0f, containerWidthPx - totalGap) / safeCols;
        return buttonWidth * 1.5f;
    }

    @Override
    public boolean onInterceptTouchEvent(MotionEvent ev) {
        if (!swipeEnabled) {
            return false;
        }
        int action = ev.getActionMasked();
        if (action == MotionEvent.ACTION_DOWN) {
            downX = ev.getX();
            downY = ev.getY();
            swiping = false;
            return false;
        }
        if (action == MotionEvent.ACTION_MOVE) {
            float dx = Math.abs(ev.getX() - downX);
            float dy = Math.abs(ev.getY() - downY);
            if (dx > touchSlop && dx > dy * 1.4f) {
                swiping = true;
                return true;
            }
        }
        if (action == MotionEvent.ACTION_CANCEL || action == MotionEvent.ACTION_UP) {
            swiping = false;
        }
        return false;
    }

    @Override
    public boolean onTouchEvent(MotionEvent ev) {
        if (!swipeEnabled) {
            return false;
        }
        int action = ev.getActionMasked();
        if (action == MotionEvent.ACTION_DOWN) {
            downX = ev.getX();
            downY = ev.getY();
            swiping = false;
            return true;
        }
        if (action == MotionEvent.ACTION_MOVE) {
            float dx = Math.abs(ev.getX() - downX);
            float dy = Math.abs(ev.getY() - downY);
            if (dx > touchSlop && dx > dy * 1.4f) {
                swiping = true;
            }
            return true;
        }
        if (action == MotionEvent.ACTION_UP) {
            float totalDx = ev.getX() - downX;
            float minSwipe = requiredSwipePx(getWidth(), gridCols, gridGapPx);
            if (swiping && minSwipe > 0f && Math.abs(totalDx) >= minSwipe) {
                Haptics.tap(this);
                listener.onPageDelta(totalDx < 0f ? 1 : -1);
            }
            swiping = false;
            return true;
        }
        if (action == MotionEvent.ACTION_CANCEL) {
            swiping = false;
        }
        return super.onTouchEvent(ev);
    }
}
