import type { MonetaryAmount } from '#lib/bindings.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import type { YearChoices } from '#lib/utils/year-choices.ts';

/** A purchase as the history shows it, whatever was bought */
export interface PurchaseRow {
  id: string;
  title: string;
  quantity: number;
  /** ISO date */
  date: string;
  /** Tells apart sellers of the same name */
  sellerId?: string | null;
  sellerName?: string | null;
  /** The total paid */
  price: MonetaryAmount;
  /** The price of each unit, when it is known */
  unitPrice?: MonetaryAmount;
}

/** What was spent, one total for each currency */
export function purchaseTotals(
  purchases: { price: MonetaryAmount }[]
): { currency: string; amount: number }[] {
  const totals: Record<string, number> = {};
  for (const { price } of purchases) {
    totals[price.currency] = (totals[price.currency] ?? 0) + Number(price.amount);
  }
  return Object.entries(totals).map(([currency, amount]) => ({ currency, amount }));
}

/** The totals as one text, such as "€10.00 + $5.00" */
export function formatPurchaseTotal(purchases: { price: MonetaryAmount }[]): string {
  return purchaseTotals(purchases)
    .map(({ amount, currency }) => regionalManager.formatCurrencyWith(amount, currency))
    .join(' + ');
}

/** What was bought from a seller on one day */
export interface PurchaseGroup {
  key: string;
  /** ISO date */
  date: string;
  sellerName?: string | null;
  purchases: PurchaseRow[];
}

/** Puts the purchases of the same day and seller together, newest first */
export function groupPurchases(purchases: PurchaseRow[]): PurchaseGroup[] {
  const groups: Record<string, PurchaseGroup> = {};
  for (const purchase of purchases) {
    const { date, sellerId, sellerName } = purchase;
    const key = `${date} ${sellerId ?? ''}`;
    groups[key] ??= { key, date, sellerName, purchases: [] };
    groups[key].purchases.push(purchase);
  }
  // ISO dates sort correctly as text
  return Object.values(groups).sort((a, b) => b.date.localeCompare(a.date));
}

export function purchaseYear({ date }: PurchaseRow): number {
  return Number(date.slice(0, 4));
}

const RECENT_YEARS = 4;

/** The years with purchases */
export function purchaseYears(purchases: PurchaseRow[]): YearChoices {
  const years = [...new Set(purchases.map(purchaseYear))].sort((a, b) => b - a);
  return { recent: years.slice(0, RECENT_YEARS), older: years.slice(RECENT_YEARS) };
}
