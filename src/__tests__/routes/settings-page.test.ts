import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

// ── Mocks ────────────────────────────────────────────────────

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [k, typeof v === 'function' ? () => k : v])
  );
});

vi.mock('#lib/paraglide/runtime.js', () => ({
  getLocale: vi.fn(() => 'en'),
  setLocale: vi.fn().mockResolvedValue(undefined)
}));

vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('#lib/toaster.ts', () => ({
  toaster: { success: vi.fn(), error: vi.fn(), loading: vi.fn(), signal: vi.fn() }
}));

const { mockFetchSettings, mockSaveSettings } = vi.hoisted(() => ({
  mockFetchSettings: vi.fn(),
  mockSaveSettings: vi.fn()
}));

vi.mock('#lib/services/settings.ts', () => ({
  getSettings: mockFetchSettings,
  updateSettings: mockSaveSettings,
  initializeSettings: vi.fn()
}));

const mockApplyLanguage = vi.hoisted(() => vi.fn().mockResolvedValue(undefined));
vi.mock('#lib/state/locale.svelte.ts', () => ({ applyLanguage: mockApplyLanguage }));

vi.mock('#lib/state/theme.svelte.ts', () => ({
  themeState: {
    apply: vi.fn()
  }
}));

const mockForceRefresh = vi.hoisted(() => vi.fn().mockResolvedValue(undefined));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => ({ forceRefresh: mockForceRefresh })
}));

// Stub complex child components
vi.mock('#lib/components/SettingsForm.svelte', async () => ({
  default: (await import('../stubs/SettingsFormStub.svelte')).default
}));
const mockCloudBackupSection = vi.hoisted(() => vi.fn());
vi.mock('#lib/features/cloud-backup/components/CloudBackupSection.svelte', () => ({
  default: mockCloudBackupSection
}));
const mockIsMobilePlatform = vi.hoisted(() => vi.fn(() => false));
vi.mock('#lib/platform.ts', () => ({ isMobilePlatform: mockIsMobilePlatform }));
vi.mock('#lib/features/settings/components/library/LibrarySection.svelte', () => ({
  default: function LibrarySectionStub() {}
}));
vi.mock('#lib/features/settings/components/AboutSection.svelte', () => ({
  default: function AboutSectionStub() {}
}));
vi.mock('#lib/features/backup/export/components/ExportArchiveSection.svelte', () => ({
  default: function ExportArchiveSectionStub() {}
}));
vi.mock('#lib/components/PageHeader.svelte', () => ({
  default: function PageHeaderStub() {}
}));

// ── Test target ───────────────────────────────────────────────

import { invoke } from '@tauri-apps/api/core';
import SettingsPage from '../../routes/settings/+page.svelte';
import { settingsState } from '#lib/state/settings.svelte.ts';
import { themeState } from '#lib/state/theme.svelte.ts';
import { toaster } from '#lib/toaster.ts';

const MOCK_SETTINGS = {
  currency: 'EUR',
  language: 'en',
  theme: 'steampunk-dark',
  measureUnit: 'Metric',
  favouriteScale: 'HO',
  powerMethod: 'DC'
};

describe('routes/settings/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.unstubAllEnvs();
  });

  it('renders without throwing', () => {
    mockFetchSettings.mockImplementation(() => new Promise(() => {}));
    expect(() => render(SettingsPage)).not.toThrow();
  });

  it('shows a loading skeleton while settings are being fetched', () => {
    mockFetchSettings.mockImplementation(() => new Promise(() => {}));
    const { container } = render(SettingsPage);
    const loadingElement = container.querySelector('.animate-pulse');
    expect(loadingElement).not.toBeNull();
  });

  it('shows an error message when the settings cannot be loaded', async () => {
    mockFetchSettings.mockResolvedValue({
      ok: false,
      error: { kind: 'database', message: 'locked' }
    });

    render(SettingsPage);

    await waitFor(() => {
      expect(screen.getByText('errors_retry_page')).toBeInTheDocument();
      expect(screen.getByRole('alert')).toHaveTextContent('error_toast_database');
    });
  });

  it('renders the settings area after a successful load', async () => {
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });

    render(SettingsPage);

    expect(await screen.findByRole('button', { name: 'submit-settings' })).toBeInTheDocument();
    expect(screen.getAllByRole('tab').map((tab) => tab.textContent?.trim())).toEqual([
      'settings_tab_preferences',
      'settings_library_title',
      'settings_tab_backup',
      'settings_tab_about'
    ]);
  });

  it('shares saved settings with the app and switches the language', async () => {
    const saved = { ...MOCK_SETTINGS, currency: 'USD', language: 'de' };
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });
    mockSaveSettings.mockResolvedValue({ ok: true, data: saved });

    render(SettingsPage);
    await fireEvent.click(await screen.findByRole('button', { name: 'submit-settings' }));

    await waitFor(() => expect(mockApplyLanguage).toHaveBeenCalledWith('de'));
    expect(settingsState.settings.currency).toBe('USD');
    expect(themeState.apply).toHaveBeenCalledWith('steampunk-dark');
    expect(mockSaveSettings).toHaveBeenCalledOnce();
    expect(toaster.success).toHaveBeenCalledWith({ title: 'settings_saved_toast' });
  });

  it('converts the purchases in another currency and counts them again', async () => {
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });
    vi.mocked(invoke).mockImplementation(async (command) =>
      command === 'convert_purchases'
        ? { convertedCount: 2, failedCount: 1 }
        : { purchaseCount: 3, unconvertedCount: 1 }
    );
    render(SettingsPage);
    await fireEvent.click(await screen.findByRole('button', { name: 'convert-purchases' }));

    await waitFor(() => expect(toaster.signal).toHaveBeenCalled());
    expect(toaster.success).toHaveBeenCalledWith({ title: 'settings_currency_converted' });
    const counted = () =>
      vi
        .mocked(invoke)
        .mock.calls.filter(([command]) => command === 'get_purchase_currency_status');
    await waitFor(() => expect(counted()).toHaveLength(2));
    expect(mockForceRefresh).toHaveBeenCalledOnce();
  });

  it('tells when the purchases cannot be converted, and changes nothing', async () => {
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });
    vi.mocked(invoke).mockImplementation(async (command) => {
      if (command === 'convert_purchases') throw { DatabaseError: { message: 'locked' } };
      return { purchaseCount: 3, unconvertedCount: 1 };
    });
    render(SettingsPage);
    await fireEvent.click(await screen.findByRole('button', { name: 'convert-purchases' }));

    await waitFor(() =>
      expect(toaster.signal).toHaveBeenCalledExactlyOnceWith('signal_toast_title', {
        description: 'error_toast_database'
      })
    );
    expect(mockForceRefresh).not.toHaveBeenCalled();
  });

  it.each([
    { dev: true, mobile: false, sections: 1 },
    { dev: true, mobile: true, sections: 0 },
    { dev: false, mobile: false, sections: 0 }
  ])('with dev $dev and mobile $mobile, shows $sections Google Drive sections', async (app) => {
    const { dev, mobile, sections } = app;
    vi.stubEnv('DEV', dev);
    mockIsMobilePlatform.mockReturnValue(mobile);
    mockCloudBackupSection.mockClear();
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });
    render(SettingsPage);

    const tab = screen.getByRole('tab', { name: 'settings_tab_backup' });
    await fireEvent.click(tab);
    await waitFor(() => expect(tab).toHaveAttribute('data-state', 'active'));

    expect(mockCloudBackupSection).toHaveBeenCalledTimes(sections);
  });

  it('keeps the language when saving fails', async () => {
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });
    mockSaveSettings.mockResolvedValue({ ok: false, error: { message: 'no' } });

    render(SettingsPage);
    await fireEvent.click(await screen.findByRole('button', { name: 'submit-settings' }));

    await waitFor(() => expect(toaster.signal).toHaveBeenCalled());
    expect(mockApplyLanguage).not.toHaveBeenCalled();
  });

  it('loads the settings on mount', async () => {
    mockFetchSettings.mockResolvedValue({ ok: true, data: MOCK_SETTINGS });

    render(SettingsPage);

    await waitFor(() => {
      expect(mockFetchSettings).toHaveBeenCalledOnce();
    });
  });
});
