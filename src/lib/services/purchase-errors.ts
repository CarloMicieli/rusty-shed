import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { normalizeError } from './tauri';

/** Tells why a purchase was not saved: a missing exchange rate can be worked around. */
export function purchaseFailureMessage(error: NormalizedError, fallback: string): string {
  return error.kind === 'exchange_rate' ? error.message : fallback;
}

/** The same, for an error that was thrown */
export function purchaseErrorMessage(error: unknown, fallback: string): string {
  return purchaseFailureMessage(normalizeError(error), fallback);
}
