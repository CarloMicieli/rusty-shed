import type { NormalizedError } from '#lib/shared/domain/index.ts';

/** Tells why a purchase was not saved: a missing exchange rate can be worked around. */
export function purchaseFailureMessage(error: NormalizedError, fallback: string): string {
  return error.kind === 'exchange_rate' ? error.message : fallback;
}
