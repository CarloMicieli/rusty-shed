import type { MonetaryAmount, WishlistItem, WishlistPriority } from '$lib/bindings';

const PRIORITY_ORDER: Record<WishlistPriority, number> = { HIGH: 0, NORMAL: 1, LOW: 2 };

/** Still to buy or on its way, as opposed to bought or ignored */
export function isOpenItem(item: WishlistItem): boolean {
  return item.status === 'WANTED' || item.status === 'ON_ORDER';
}

/** Splits a list into what is still to buy and the rest, each with the highest priority first. */
export function groupWishlistItems(items: WishlistItem[]): {
  open: WishlistItem[];
  closed: WishlistItem[];
} {
  // The sort is stable, so models with the same priority keep the order of the list
  const sorted = [...items].sort((a, b) => PRIORITY_ORDER[a.priority] - PRIORITY_ORDER[b.priority]);
  return {
    open: sorted.filter(isOpenItem),
    closed: sorted.filter((item) => !isOpenItem(item))
  };
}

/** Adds up target prices, one total per currency, and counts the models without one. */
export function sumTargetPrices(items: WishlistItem[]): {
  totals: { amount: number; currency: MonetaryAmount['currency'] }[];
  unpricedCount: number;
} {
  const totals: { amount: number; currency: MonetaryAmount['currency'] }[] = [];
  let unpricedCount = 0;

  for (const { desiredPrice } of items) {
    if (!desiredPrice) {
      unpricedCount += 1;
      continue;
    }
    const amount = Number(desiredPrice.amount);
    const total = totals.find((entry) => entry.currency === desiredPrice.currency);
    if (total) total.amount += amount;
    else totals.push({ amount, currency: desiredPrice.currency });
  }

  return { totals, unpricedCount };
}
