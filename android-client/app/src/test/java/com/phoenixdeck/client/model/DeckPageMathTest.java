package com.phoenixdeck.client.model;

import static org.junit.Assert.assertEquals;

import org.junit.Test;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

public class DeckPageMathTest {

    private static DeckItemModel item(String id, int page) {
        return new DeckItemModel(
                id, page, 0, 0, 1, 1, "button", id,
                "sparkle", "", "", true, "shortcut", "", "", "", 0, 100);
    }

    @Test
    public void pageCountIsAtLeastOneAndReflectsHighestPage() {
        assertEquals(1, DeckPageMath.pageCount(null));
        assertEquals(1, DeckPageMath.pageCount(Collections.emptyList()));
        assertEquals(1, DeckPageMath.pageCount(Arrays.asList(item("a", 0), item("b", 0))));
        assertEquals(3, DeckPageMath.pageCount(Arrays.asList(item("a", 0), item("c", 2))));
    }

    @Test
    public void clampAndFilterWorkAcrossPages() {
        assertEquals(0, DeckPageMath.clampPage(-2, 3));
        assertEquals(2, DeckPageMath.clampPage(5, 3));
        assertEquals(0, DeckPageMath.clampPage(2, 1));

        List<DeckItemModel> all = Arrays.asList(item("p0a", 0), item("p1a", 1), item("p0b", 0));
        List<DeckItemModel> page0 = DeckPageMath.itemsForPage(all, 0);
        assertEquals(2, page0.size());
        assertEquals("p0a", page0.get(0).id);
        assertEquals("p0b", page0.get(1).id);

        List<DeckItemModel> page1 = DeckPageMath.itemsForPage(all, 1);
        assertEquals(1, page1.size());
        assertEquals("p1a", page1.get(0).id);
    }
}
