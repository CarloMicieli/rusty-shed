/** What was paid for a whole purchase, in minor units */
export interface PaidTotal {
  quantity: number;
  total: number;
}

/** The price of one unit, rounded as the total may not be a multiple of the quantity */
export const unitPriceOf = ({ quantity, total }: PaidTotal): number => Math.round(total / quantity);

/**
 * What a purchase costs. One that is edited keeps the total that was paid until its price or its
 * quantity changes: three pieces for 10.00 are 3.33 each, and must not become 9.99.
 */
export function totalPriceOf(
  unitPrice: number,
  quantity: number,
  paid: PaidTotal | null = null
): number {
  const isUnchanged = paid?.quantity === quantity && unitPriceOf(paid) === unitPrice;
  return isUnchanged ? paid.total : unitPrice * quantity;
}
