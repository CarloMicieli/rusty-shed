/**
 * Whether the deposit of a pre-order is higher than its total price, both in one currency. As in
 * the backend, a total of zero is not known.
 */
export function exceedsTotal(deposit: number | null, total: number | null): boolean {
  return !!deposit && !!total && deposit > total;
}
