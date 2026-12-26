import type { MonetaryAmount } from '#lib/bindings.ts';

/** A purchase as the history shows it, whatever was bought */
export interface PurchaseRow {
  id: string;
  title: string;
  quantity: number;
  /** ISO date */
  date: string;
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
