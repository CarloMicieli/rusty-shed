import {
  commands,
  type PurchaseConversionReport,
  type PurchaseCurrencyStatus
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** How many purchases there are, and how many are in another currency than the settings */
export function getStatus(): Promise<SafeResult<PurchaseCurrencyStatus>> {
  return safeCmd(() => commands.getPurchaseCurrencyStatus());
}

/** Converts the purchases that are in another currency, and tells how many worked */
export function convertPurchases(): Promise<SafeResult<PurchaseConversionReport>> {
  return safeCmd(() => commands.convertPurchases());
}
