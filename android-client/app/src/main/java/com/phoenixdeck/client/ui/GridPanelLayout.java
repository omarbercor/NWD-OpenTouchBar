package com.phoenixdeck.client.ui;

import android.content.Context;
import android.view.View;
import android.view.ViewGroup;

import com.phoenixdeck.client.model.DeckGridMath;
import com.phoenixdeck.client.model.DeckGridMath.CellRect;
import com.phoenixdeck.client.model.DeckItemModel;

/**
 * Lightweight API 19+-safe grid ViewGroup supporting arbitrary row and column spans.
 */
public final class GridPanelLayout extends ViewGroup {

    private int rows = 2;
    private int cols = 4;
    private int gapPx = 12;

    public GridPanelLayout(Context context) {
        super(context);
    }

    public void configureGrid(int rows, int cols, int gapPx) {
        this.rows = Math.max(1, rows);
        this.cols = Math.max(1, cols);
        this.gapPx = Math.max(0, gapPx);
        requestLayout();
    }

    /** LayoutParams carrying the JSON item grid coordinates and spans. */
    public static final class GridCellParams extends LayoutParams {
        public final int row;
        public final int col;
        public final int rowSpan;
        public final int colSpan;

        public GridCellParams(DeckItemModel item) {
            super(MATCH_PARENT, MATCH_PARENT);
            this.row = item.row;
            this.col = item.col;
            this.rowSpan = item.rowSpan;
            this.colSpan = item.colSpan;
        }
    }

    @Override
    protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
        int width = MeasureSpec.getSize(widthMeasureSpec);
        int height = MeasureSpec.getSize(heightMeasureSpec);
        setMeasuredDimension(width, height);

        int count = getChildCount();
        for (int i = 0; i < count; i++) {
            View child = getChildAt(i);
            if (child.getVisibility() == GONE) {
                continue;
            }
            LayoutParams rawLp = child.getLayoutParams();
            if (!(rawLp instanceof GridCellParams)) {
                continue;
            }
            GridCellParams lp = (GridCellParams) rawLp;
            CellRect rect = DeckGridMath.computeCellRect(
                    width, height, rows, cols, gapPx, lp.row, lp.col, lp.rowSpan, lp.colSpan);
            child.measure(
                    MeasureSpec.makeMeasureSpec(rect.width, MeasureSpec.EXACTLY),
                    MeasureSpec.makeMeasureSpec(rect.height, MeasureSpec.EXACTLY));
        }
    }

    @Override
    protected void onLayout(boolean changed, int l, int t, int r, int b) {
        int width = r - l;
        int height = b - t;
        int count = getChildCount();
        for (int i = 0; i < count; i++) {
            View child = getChildAt(i);
            if (child.getVisibility() == GONE) {
                continue;
            }
            LayoutParams rawLp = child.getLayoutParams();
            if (!(rawLp instanceof GridCellParams)) {
                continue;
            }
            GridCellParams lp = (GridCellParams) rawLp;
            CellRect rect = DeckGridMath.computeCellRect(
                    width, height, rows, cols, gapPx, lp.row, lp.col, lp.rowSpan, lp.colSpan);
            child.layout(rect.left, rect.top, rect.left + rect.width, rect.top + rect.height);
        }
    }
}
