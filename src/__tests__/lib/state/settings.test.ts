import { beforeEach, describe, expect, it, vi } from 'vitest';

const commandMocks = vi.hoisted(() => ({
  getSettings: vi.fn(),
  updateSettings: vi.fn(),
  initializeSettings: vi.fn()
}));
const logMocks = vi.hoisted(() => ({ debug: vi.fn(), error: vi.fn(), warn: vi.fn() }));

vi.mock('#lib/bindings.ts', () => ({ commands: commandMocks }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: logMocks }));

import { regionalManager } from '#lib/state/regional.svelte.ts';
import { SettingsState, settingsState } from '#lib/state/settings.svelte.ts';
import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
import type { UserSettings_Serialize } from '#lib/bindings.ts';

const baseSettings: UserSettings_Serialize = {
  currency: 'EUR',
  language: 'en',
  theme: 'steampunk-dark',
  measureUnit: 'Metric',
  favouriteScale: 'H0',
  powerMethod: 'DC',
  has_completed_onboarding: false,
  catalogueBaseUrl: 'https://example.com/models',
  developerMode: false
};

describe('SettingsState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('loads the settings', async () => {
    commandMocks.getSettings.mockResolvedValue(baseSettings);
    const state = new SettingsState();

    expect(await state.load()).toEqual({ ok: true, data: baseSettings });
    expect(state.settings).toEqual(baseSettings);
  });

  it('returns a load failure and keeps the settings', async () => {
    commandMocks.getSettings.mockRejectedValue(new Error('Cannot read settings'));
    const state = new SettingsState();
    const original = { ...state.settings };

    expect(await state.load()).toMatchObject({
      ok: false,
      error: { message: 'Cannot read settings' }
    });
    expect(state.settings).toEqual(original);
    expect(logMocks.error).toHaveBeenCalledOnce();
  });

  it('saves some settings and keeps what the backend returns', async () => {
    commandMocks.updateSettings.mockResolvedValue({ ...baseSettings, currency: 'USD' });
    const state = new SettingsState();

    const result = await state.update({ currency: 'USD' });

    expect(result.ok).toBe(true);
    expect(commandMocks.updateSettings).toHaveBeenCalledWith({ currency: 'USD' });
    expect(state.settings.currency).toBe('USD');
  });

  it('returns a save failure and keeps the settings', async () => {
    commandMocks.updateSettings.mockRejectedValue(new Error('Invalid settings'));
    const state = new SettingsState();

    expect(await state.update({ currency: 'JPY' })).toMatchObject({
      ok: false,
      error: { message: 'Invalid settings' }
    });
    expect(state.settings.currency).toBe('EUR');
  });

  it('initializes the settings, then marks the onboarding as completed', async () => {
    commandMocks.initializeSettings.mockResolvedValue(baseSettings);
    commandMocks.updateSettings.mockResolvedValue({
      ...baseSettings,
      has_completed_onboarding: true
    });
    const state = new SettingsState();

    await state.initialize();
    expect(state.settings).toEqual(baseSettings);

    await state.markOnboardingCompleted();
    expect(state.settings.has_completed_onboarding).toBe(true);
    expect(commandMocks.updateSettings).toHaveBeenCalledWith({ hasCompletedOnboarding: true });
  });

  it('throws when the settings cannot be initialized, without changing them', async () => {
    commandMocks.initializeSettings.mockRejectedValue(new Error('Initialization failed'));
    const state = new SettingsState();
    const original = { ...state.settings };

    await expect(state.initialize()).rejects.toThrow('Initialization failed');
    expect(state.settings).toEqual(original);
  });

  it('throws when the onboarding cannot be marked as completed', async () => {
    commandMocks.updateSettings.mockRejectedValue(new Error('disk full'));

    await expect(new SettingsState().markOnboardingCompleted()).rejects.toThrow('disk full');
  });

  it('shows a saved currency in every amount, and starts new purchases with it', async () => {
    commandMocks.updateSettings.mockResolvedValue({ ...baseSettings, currency: 'USD' });
    expect(regionalManager.formatCurrency(1250)).toContain('€');

    await settingsState.update({ currency: 'USD' });

    expect(regionalManager.formatCurrency(1250)).toBe('$12.50');
    expect(preferredCurrency()).toBe('USD');
  });
});
