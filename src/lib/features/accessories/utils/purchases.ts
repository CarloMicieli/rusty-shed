import type { MonetaryAmount } from '$lib/bindings';

/** A purchase as the history shows it, whatever was bought */
export interface PurchaseRow {
  id: string;
  title: string;
  quantity: number;
  /** ISO date */
  date: string;
  sellerName?: string | null;
  price: MonetaryAmount;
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
