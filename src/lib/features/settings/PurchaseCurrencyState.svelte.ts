import type { PurchaseConversionReport, PurchaseCurrencyStatus } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/PurchaseCurrencyService';

/** How many purchases depend on the currency of the settings. The settings page creates it. */
export class PurchaseCurrencyState {
  #status = $state.raw<PurchaseCurrencyStatus | null>(null);
  #isConverting = $state(false);
  #request = 0;

  /** Null until it is known. The backend checks it again before it changes the currency. */
  get status(): PurchaseCurrencyStatus | null {
    return this.#status;
  }

  get isConverting(): boolean {
    return this.#isConverting;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    const result = await logged('[Settings] Failed to count the purchases', service.getStatus());
    if (request === this.#request && result.ok) this.#status = result.data;
  }

  /** Converts the purchases that are in another currency, and counts them again */
  async convert(): Promise<SafeResult<PurchaseConversionReport>> {
    this.#isConverting = true;
    const result = await logged(
      '[Settings] Failed to convert the purchases',
      service.convertPurchases()
    );
    if (result.ok) await this.load();
    this.#isConverting = false;
    return result;
  }
}
