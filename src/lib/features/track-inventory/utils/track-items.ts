import type {
  TrackInventoryItemView,
  TrackProductView,
  TrackPurchaseView,
  TrackType
} from '$lib/bindings';
import * as m from '$lib/paraglide/messages.js';

/** What is still to buy comes first */
export const TRACK_GROUPS = ['missing', 'inStock'] as const;

export type TrackGroupId = (typeof TRACK_GROUPS)[number];

export interface TrackGroup {
  id: TrackGroupId;
  items: TrackInventoryItemView[];
}

export function trackTypeLabel(type: TrackType): string {
  switch (type) {
    case 'STRAIGHT':
      return m.enum_track_type_straight();
    case 'CURVE':
      return m.enum_track_type_curve();
    case 'TURNOUT':
      return m.enum_track_type_turnout();
    case 'FLEX_TRACK':
      return m.enum_track_type_flex_track();
    default:
      return type;
  }
}

export function trackTitle(product: TrackProductView): string {
  return product.description || `${product.manufacturer_name} ${product.product_code}`;
}

/** How many pieces are still to buy */
export function shortage(item: TrackInventoryItemView): number {
  return Math.max(0, item.required - item.quantity);
}

/** Looks for the text in everything the table shows about a piece */
export function matchesQuery({ track_product: product }: TrackInventoryItemView, query: string) {
  const q = query.trim().toLowerCase();
  return [
    trackTitle(product),
    `${product.manufacturer_name} ${product.product_code}`,
    trackTypeLabel(product.track_type)
  ].some((value) => value.toLowerCase().includes(q));
}

/** Splits the pieces by whether some are still to buy, leaving out empty groups. */
export function groupItems(items: TrackInventoryItemView[]): TrackGroup[] {
  const isMissing = (item: TrackInventoryItemView) => shortage(item) > 0;
  return [
    { id: 'missing' as const, items: items.filter(isMissing) },
    { id: 'inStock' as const, items: items.filter((item) => !isMissing(item)) }
  ].filter((group) => group.items.length > 0);
}

/** What was spent, one total for each currency */
export function purchaseTotals(
  purchases: TrackPurchaseView[]
): { currency: string; amount: number }[] {
  const totals: Record<string, number> = {};
  for (const { price } of purchases) {
    totals[price.currency] = (totals[price.currency] ?? 0) + Number(price.amount);
  }
  return Object.entries(totals).map(([currency, amount]) => ({ currency, amount }));
}
