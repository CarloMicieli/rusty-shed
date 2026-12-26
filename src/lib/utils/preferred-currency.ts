import type { Currency } from '#lib/bindings.ts';
import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
import { currencySchema } from '#lib/schemas/common.ts';

/** The currency of the settings, which are text: a purchase starts with it. */
export function preferredCurrency(): Currency {
  return currencySchema.catch('EUR').parse(settingsState.settings.currency);
}
