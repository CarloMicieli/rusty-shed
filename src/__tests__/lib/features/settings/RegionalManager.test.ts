import { beforeEach, describe, expect, it, vi } from 'vitest';

const commandMocks = vi.hoisted(() => ({ getLocale: vi.fn() }));
vi.mock('$lib/bindings', () => ({ commands: commandMocks }));

import { regionalManager, resolveLocale } from '$lib/features/settings/RegionalManager.svelte';
import { settingsState } from '$lib/features/settings/SettingsState.svelte';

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
