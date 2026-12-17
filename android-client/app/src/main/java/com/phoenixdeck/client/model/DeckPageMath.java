package com.phoenixdeck.client.model;

import java.util.ArrayList;
import java.util.List;

/**
 * Pure page-counting, clamping, and filtering helpers for multi-page deck grids.
 */
public final class DeckPageMath {

    private DeckPageMath() {}

    public static int pageCount(List<DeckItemModel> items) {
        if (items == null || items.isEmpty()) {
            return 1;
        }
        int maxPage = 0;
        for (DeckItemModel item : items) {
            if (item != null && item.page > maxPage) {
                maxPage = item.page;
            }
        }
        return maxPage + 1;
    }

    public static int clampPage(int page, int totalPages) {
        if (totalPages <= 1) {
            return 0;
        }
        return Math.max(0, Math.min(page, totalPages - 1));
    }

    public static List<DeckItemModel> itemsForPage(List<DeckItemModel> items, int page) {
        List<DeckItemModel> filtered = new ArrayList<>();
        if (items == null) {
            return filtered;
        }
        for (DeckItemModel item : items) {
            if (item != null && item.page == page) {
                filtered.add(item);
            }
        }
        return filtered;
    }
}
