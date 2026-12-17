package com.phoenixdeck.client.model;

/**
 * Pure geometry helper computing cell pixel rectangles for arbitrary grid spans.
 * Zero Android framework dependencies so JVM unit tests run directly.
 */
public final class DeckGridMath {

    /** Pixel bounds for a single laid-out grid tile. */
    public static final class CellRect {
        public final int left;
        public final int top;
        public final int width;
        public final int height;

        public CellRect(int left, int top, int width, int height) {
            this.left = left;
            this.top = top;
            this.width = width;
            this.height = height;
        }
    }

    private DeckGridMath() {}

    public static CellRect computeCellRect(
            int totalWidth,
            int totalHeight,
            int rows,
            int cols,
            int gapPx,
            int row,
            int col,
            int rowSpan,
            int colSpan) {
        int safeRows = Math.max(1, rows);
        int safeCols = Math.max(1, cols);
        int safeGap = Math.max(0, gapPx);

        int safeRow = Math.max(0, Math.min(row, safeRows - 1));
        int safeCol = Math.max(0, Math.min(col, safeCols - 1));
        int clampedRowSpan = Math.max(1, Math.min(rowSpan, safeRows - safeRow));
        int clampedColSpan = Math.max(1, Math.min(colSpan, safeCols - safeCol));

        float cellW = Math.max(0, totalWidth - safeGap * (safeCols - 1)) / (float) safeCols;
        float cellH = Math.max(0, totalHeight - safeGap * (safeRows - 1)) / (float) safeRows;

        int left = Math.round(safeCol * (cellW + safeGap));
        int top = Math.round(safeRow * (cellH + safeGap));
        int width = Math.max(0, Math.round(clampedColSpan * cellW + (clampedColSpan - 1) * safeGap));
        int height = Math.max(0, Math.round(clampedRowSpan * cellH + (clampedRowSpan - 1) * safeGap));
        return new CellRect(left, top, width, height);
    }
}
