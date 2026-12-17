import type { DeckItem } from '../types/studio';

export function getItemPage(item: DeckItem): number {
  return Math.max(0, item.page ?? 0);
}

export function computePageCount(items: DeckItem[], minPages = 1): number {
  let maxPage = 0;
  for (const item of items) {
    const p = getItemPage(item);
    if (p > maxPage) maxPage = p;
  }
  return Math.max(1, minPages, maxPage + 1);
}

export function removePageFromItems(items: DeckItem[], pageToRemove: number): DeckItem[] {
  return items
    .filter((item) => getItemPage(item) !== pageToRemove)
    .map((item) => {
      const p = getItemPage(item);
      return p > pageToRemove ? { ...item, page: p - 1 } : item;
    });
}
