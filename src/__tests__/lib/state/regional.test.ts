import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const commandMocks = vi.hoisted(() => ({ getLocale: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands: commandMocks }));

import { currencyOfLocale, regionalManager, resolveLocale } from '#lib/state/regional.svelte.ts';
import { settingsState } from '#lib/state/settings.svelte.ts';
import { InvalidInputError } from '#lib/utils/user-input.ts';

describe('resolveLocale', () => {
  it.each([
    ['it', 'en-US', 'it-US'],
    ['it', 'it-IT', 'it-IT'],
    ['en', 'it-IT', 'en-IT'],
    ['it', 'it', 'it'],
    ['it', 'not a locale', 'it']
  ])('combines language %s with system %s', (language, system, expected) => {
    expect(resolveLocale(language, system)).toBe(expected);
  });
});

describe('currencyOfLocale', () => {
  it.each([
    ['de-CH', 'CHF'],
    ['en-GB', 'GBP'],
    ['it-IT', 'EUR'],
    ['pl-PL', 'EUR'],
    ['en', 'EUR'],
    ['not a locale', 'EUR'],
    [null, 'EUR']
  ])('%s → %s', (locale, expected) => {
    expect(currencyOfLocale(locale)).toBe(expected);
  });
});

describe('regionalManager numbers and moments', () => {
  it('formats a number and a moment as the language does', () => {
    settingsState.settings.language = 'it';
    expect(regionalManager.formatNumber(12345.5)).toBe('12.345,5');
    // Without a zone the time is the one here
    expect(regionalManager.formatDateTime('2025-12-26T10:30:00')).toBe('26 dic 2025, 10:30');
  });

  it('shows a wrong moment as it is', () => {
    expect(regionalManager.formatDateTime('soon')).toBe('soon');
  });
});

describe('regionalManager dates', () => {
  beforeEach(() => {
    settingsState.settings.language = 'en';
  });

  it('follows the app language on an English system', async () => {
    commandMocks.getLocale.mockResolvedValue('en-US');
    await regionalManager.init();
    expect(regionalManager.formatDate('2025-12-26')).toBe('Dec 26, 2025');

    settingsState.settings.language = 'it';
    expect(regionalManager.formatDate('2025-12-26')).toBe('26 dic 2025');
  });

  it('keeps the regional date order when the app is in English', async () => {
    commandMocks.getLocale.mockResolvedValue('it-IT');
    await regionalManager.init();
    expect(regionalManager.formatDate('2025-12-26')).toBe('26 Dec 2025');
  });
});

describe('regionalManager lengths', () => {
  afterEach(() => {
    settingsState.settings.measureUnit = 'Metric';
  });

  it('shows and reads millimetres as they are', () => {
    expect(regionalManager.formatLength(210.55)).toBe('210.55 mm');
    expect(regionalManager.lengthInput(210.55)).toBe('210.55');
    expect(regionalManager.parseLength('210,55', 172)).toBe(210.55);
  });

  it('shows and reads inches', () => {
    settingsState.settings.measureUnit = 'Imperial';
    expect(regionalManager.formatLength(172)).toBe('6.77 in');
    expect(regionalManager.lengthInput(172)).toBe('6.77');
    expect(regionalManager.lengthInput(null)).toBe('');
    expect(regionalManager.parseLength('10', 172)).toBe(254);
    expect(regionalManager.parseLength(' ', 172)).toBeNull();
    for (const text of ['0', '-1', '0.001', 'long']) {
      expect(() => regionalManager.parseLength(text, 172)).toThrow(InvalidInputError);
    }
  });

  it('keeps the stored length when the shown inches are typed again', () => {
    settingsState.settings.measureUnit = 'Imperial';
    for (const stored of [172.04, 171.9, 1120]) {
      const shown = regionalManager.lengthInput(stored);
      expect(regionalManager.parseLength(shown, stored)).toBe(stored);
      expect(regionalManager.parseLength(`${shown.replace('.', ',')}0`, stored)).toBe(stored);
    }
  });

  it('shows the inches that were typed once they are stored', () => {
    settingsState.settings.measureUnit = 'Imperial';
    for (let hundredths = 1; hundredths <= 5000; hundredths++) {
      const typed = (hundredths / 100).toFixed(2);
      const stored = regionalManager.parseLength(typed, null);
      expect(regionalManager.lengthInput(stored)).toBe(typed);
    }
  });
});
