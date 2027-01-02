import type {
  MonetaryAmount,
  WishlistItem,
  WishlistItemView,
  WishlistPriority
} from '#lib/bindings.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';

const PRIORITY_ORDER: Record<WishlistPriority, number> = { HIGH: 0, NORMAL: 1, LOW: 2 };

/** Still to buy or on its way, as opposed to bought or ignored */
export function isOpenItem(item: WishlistItem): boolean {
  return item.status === 'WANTED' || item.status === 'ON_ORDER';
}

const compareText = (a: string, b: string) =>
  a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' });

/** The highest priority first, then by manufacturer and product code */
function compareItems(a: WishlistItemView, b: WishlistItemView): number {
  return (
    PRIORITY_ORDER[a.priority] - PRIORITY_ORDER[b.priority] ||
    compareText(a.railwayModel.manufacturer, b.railwayModel.manufacturer) ||
    compareText(a.railwayModel.productCode, b.railwayModel.productCode)
  );
}

/** Splits a list into what is still to buy and the rest, each sorted by `compareItems`. */
export function groupWishlistItems(items: WishlistItemView[]): {
  open: WishlistItemView[];
  closed: WishlistItemView[];
} {
  const sorted = [...items].sort(compareItems);
  return {
    open: sorted.filter(isOpenItem),
    closed: sorted.filter((item) => !isOpenItem(item))
  };
}

export interface PriceRange {
  min: number;
  max: number;
  currency: MonetaryAmount['currency'];
}

/**
 * The lowest and highest price sellers asked, one range per currency, or the estimated price
 * when none was recorded.
 */
export function priceRanges({ trackedPrices, desiredPrice }: WishlistItem): PriceRange[] {
  const prices =
    trackedPrices.length > 0
      ? trackedPrices.map(({ price }) => price)
      : desiredPrice
        ? [desiredPrice]
        : [];
  const ranges: PriceRange[] = [];

  for (const { amount: value, currency } of prices) {
    const amount = Number(value);
    const range = ranges.find((entry) => entry.currency === currency);
    if (range) {
      range.min = Math.min(range.min, amount);
      range.max = Math.max(range.max, amount);
    } else {
      ranges.push({ min: amount, max: amount, currency });
    }
  }

  return ranges;
}

/** The price to show in a list, such as "€220.00 – €250.00"; null when there is none. */
export function formatItemPrice(item: WishlistItem): string | null {
  const texts = priceRanges(item).map(({ min, max, currency }) =>
    [...new Set([min, max])]
      .map((amount) => regionalManager.formatCurrencyWith(amount, currency))
      .join(' – ')
  );
  return texts.join(' / ') || null;
}

/** Adds up estimated prices, one total per currency, and counts the models without one. */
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
