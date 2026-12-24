import type { Currency } from '$lib/bindings';
import { settingsState } from '$lib/features/settings/SettingsState.svelte';
import { currencySchema } from '$lib/schemas/common';

/** The currency of the settings, which are text: a purchase starts with it. */
export function preferredCurrency(): Currency {
  return currencySchema.catch('EUR').parse(settingsState.settings.currency);
}
