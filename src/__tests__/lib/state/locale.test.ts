import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { baseLocale, setLocale } from '#lib/paraglide/runtime.js';

/** Loads the module again, as when the app starts */
async function startApp() {
  vi.resetModules();
  return import('#lib/state/locale.svelte.ts');
}

describe('language of the page', () => {
  beforeEach(() => {
    document.documentElement.lang = 'en';
  });

  afterEach(async () => {
    await setLocale(baseLocale, { reload: false });
  });

  it('is the language of the app from the start', async () => {
    await setLocale('de', { reload: false });
    await startApp();

    expect(document.documentElement.lang).toBe('de');
  });

  it('follows a change of language', async () => {
    const { applyLanguage, localeState } = await startApp();
    await applyLanguage('it');

    expect(localeState.activeLocale).toBe('it');
    expect(document.documentElement.lang).toBe('it');
  });
});
