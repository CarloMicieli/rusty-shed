import { getLocale, setLocale } from '#lib/paraglide/runtime.js';
import type { Language } from '#lib/bindings.ts';

/**
 * Locale Store - Runes-based singleton
 * Manages the active language preference
 */
class LocaleStateClass {
  activeLocale = $state<Language>((getLocale() as Language) ?? 'en');

  setActiveLocale(locale: Language): void {
    this.activeLocale = locale;
  }
}

// Singleton instance
export const localeState = new LocaleStateClass();

/**
 * Backwards-compat: Legacy function for migration path
 */
export function setActiveLocale(locale: Language): void {
  localeState.setActiveLocale(locale);
}

/**
 * Switch the interface to a language without reloading the app.
 * The root layout redraws when `activeLocale` changes, as messages are not reactive.
 */
export async function applyLanguage(language: Language): Promise<void> {
  if (language !== getLocale()) await setLocale(language, { reload: false });
  setActiveLocale(language);
}
