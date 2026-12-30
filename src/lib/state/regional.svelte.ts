/**
 * RegionalManager — singleton for locale-aware formatting.
 *
 * Combines the app language with the region of the OS locale (detected at startup
 * via Tauri), and derives currency / unit-system preferences from SettingsState. Provides reactive Intl-based
 * formatters for dates, currency amounts, and lengths.
 */

import type { Currency } from '#lib/bindings.ts';
import { settingsState } from './settings.svelte';
import { getSystemLocale } from '#lib/services/settings.ts';
import { log } from '#lib/tauri-logger.ts';
import { InvalidInputError, parsePositiveNumber } from '#lib/utils/user-input.ts';
import * as m from '#lib/paraglide/messages.js';

const MM_PER_INCH = 25.4;

/**
 * The app language with the region of the OS, e.g. Italian on a US system gives `it-US`:
 * Italian month names, so that dates never mix languages with the text around them.
 */
export function resolveLocale(language: string, systemLocale: string): string {
  try {
    const { region } = new Intl.Locale(systemLocale);
    return new Intl.Locale(language, { region }).toString();
  } catch {
    return language;
  }
}

const CURRENCY_BY_REGION: Record<string, Currency> = {
  US: 'USD',
  GB: 'GBP',
  JP: 'JPY',
  CH: 'CHF',
  LI: 'CHF'
};

/** The currency of the region in a locale such as `de-CH`, or the euro if it is not supported */
export function currencyOfLocale(locale: string | null): Currency {
  if (!locale) return 'EUR';
  try {
    return CURRENCY_BY_REGION[new Intl.Locale(locale).region ?? ''] ?? 'EUR';
  } catch {
    return 'EUR';
  }
}

class RegionalManager {
  /** Null until it is known */
  #systemLocale = $state<string | null>(null);

  locale = $derived(resolveLocale(settingsState.settings.language, this.#systemLocale ?? 'en-US'));

  /** What the region of the system suggests, whatever the settings say */
  localCurrency = $derived(currencyOfLocale(this.#systemLocale));

  // Derived directly from SettingsState — stay in sync automatically
  currency = $derived(settingsState.settings.currency);
  unitSystem = $derived(settingsState.settings.measureUnit);

  // Reactive formatter instances — rebuilt whenever locale or currency changes
  #dateFormatter = $derived(new Intl.DateTimeFormat(this.locale, { dateStyle: 'medium' }));
  #dateTimeFormatter = $derived(
    new Intl.DateTimeFormat(this.locale, { dateStyle: 'medium', timeStyle: 'short' })
  );
  #numberFormatter = $derived(new Intl.NumberFormat(this.locale));
  #currencyFormatter = $derived(
    new Intl.NumberFormat(this.locale, {
      style: 'currency',
      currency: this.currency,
      minimumFractionDigits: 2,
      maximumFractionDigits: 2
    })
  );

  /** Call once at app startup (after settingsState.initialize()). */
  async init(): Promise<void> {
    const result = await getSystemLocale();
    if (!result.ok) {
      log.warn(`Could not detect the locale of the system: ${result.error.message}`);
    } else if (result.data) {
      this.#systemLocale = result.data;
    }
  }

  /**
   * Format a Date object or ISO string (YYYY-MM-DD) using the current locale.
   * Uses local-timezone parsing to avoid UTC-offset display bugs.
   */
  formatDate(dateOrIso: Date | string): string {
    const date =
      typeof dateOrIso === 'string'
        ? (() => {
            const [y, mo, d] = dateOrIso.split('-').map(Number);
            return new Date(y, mo - 1, d);
          })()
        : dateOrIso;
    return this.#dateFormatter.format(date);
  }

  /** A moment, such as `2025-12-26T10:30:00Z`, with its time here; a wrong one stays as it is */
  formatDateTime(isoDateTime: string): string {
    const date = new Date(isoDateTime);
    return Number.isNaN(date.getTime()) ? isoDateTime : this.#dateTimeFormatter.format(date);
  }

  formatNumber(value: number): string {
    return this.#numberFormatter.format(value);
  }

  /**
   * Format an amount stored as integer cents using the user's default currency
   * and current locale.
   */
  formatCurrency(cents: number | bigint): string {
    return this.#currencyFormatter.format(Number(cents) / 100);
  }

  /**
   * Format an amount in any explicit currency using the current locale.
   * Use this when the price currency may differ from the user's default currency.
   */
  formatCurrencyWith(cents: number | bigint, currency: string): string {
    try {
      return new Intl.NumberFormat(this.locale, {
        style: 'currency',
        currency,
        minimumFractionDigits: 2,
        maximumFractionDigits: 2
      }).format(Number(cents) / 100);
    } catch {
      return `${currency} ${(Number(cents) / 100).toFixed(2)}`;
    }
  }

  /**
   * Return the symbol character for any currency code using the current locale.
   * Replaces getCurrencySymbol() from #lib/utils/currency.
   */
  getCurrencySymbol(currency: string): string {
    try {
      return (
        new Intl.NumberFormat(this.locale, { style: 'currency', currency })
          .formatToParts(0)
          .find((p) => p.type === 'currency')?.value ?? currency
      );
    } catch {
      return currency;
    }
  }

  /**
   * Format a length in millimetres, converting to inches when Imperial is selected.
   */
  formatLength(mm: number): string {
    return `${this.lengthInput(mm)} ${this.unitSystem === 'Imperial' ? 'in' : 'mm'}`;
  }

  /** A length in millimetres as the text to edit: the shown number, without its unit. */
  lengthInput(mm: number | null): string {
    if (mm === null) return '';
    return this.unitSystem === 'Imperial' ? (mm / MM_PER_INCH).toFixed(2) : String(mm);
  }

  /**
   * Read a length typed in the shown unit as millimetres, or null for an empty text.
   * Inches are shown rounded, so typing the shown number keeps `currentMm` as it is.
   */
  parseLength(text: string, currentMm: number | null): number | null {
    const value = parsePositiveNumber(text);
    if (value === null || this.unitSystem !== 'Imperial') return value;
    if (currentMm !== null && value === Number(this.lengthInput(currentMm))) return currentMm;
    // A tenth of a millimetre is finer than the hundredth of an inch that is shown
    const mm = Math.round(value * MM_PER_INCH * 10) / 10;
    if (mm === 0) throw new InvalidInputError(m.input_invalid_length());
    return mm;
  }
}

export const regionalManager = new RegionalManager();
