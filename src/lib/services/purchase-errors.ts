import { normalizeError } from './tauri';

/** Tells why a purchase was not saved: a missing exchange rate can be worked around. */
export function purchaseErrorMessage(error: unknown, fallback: string): string {
  const { kind, message } = normalizeError(error);
  return kind === 'exchange_rate' ? message : fallback;
}
