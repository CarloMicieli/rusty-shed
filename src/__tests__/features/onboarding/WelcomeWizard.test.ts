import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [k, typeof v === 'function' ? () => k : v])
  );
});

const mocks = vi.hoisted(() => ({
  updateSettings: vi.fn(),
  initDatabase: vi.fn(),
  applyTheme: vi.fn(),
  applyLanguage: vi.fn(),
  settings: {
    currency: 'EUR',
    language: 'it',
    theme: 'steampunk-dark',
    measureUnit: 'Metric',
    favouriteScale: '',
    powerMethod: 'DC',
    has_completed_onboarding: false
  },
  cloud: {
    backups: [] as Array<Record<string, unknown>>,
    isConnected: false,
    isOnline: true,
    connectivity: { isOnline: true, checkedAt: '2026-05-21T10:00:00Z' },
    accountChange: null,
    isBackingUp: false,
    email: null as string | null,
    error: null,
    backupsError: null,
    start: vi.fn(),
    connect: vi.fn(),
    restore: vi.fn()
  }
}));

vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({ onDragDropEvent: vi.fn().mockResolvedValue(vi.fn()) })
}));
vi.mock('#lib/services/app-shell.ts', () => ({ initDatabase: mocks.initDatabase }));
vi.mock('#lib/state/theme.svelte.ts', () => ({ themeState: { apply: mocks.applyTheme } }));
vi.mock('#lib/state/locale.svelte.ts', () => ({
  applyLanguage: mocks.applyLanguage,
  localeState: { activeLocale: 'it' }
}));
vi.mock('#lib/state/settings.svelte.ts', () => ({
  settingsState: {
    settings: mocks.settings,
    update: mocks.updateSettings
  }
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => ({ forceRefresh: vi.fn() })
}));
vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', () => ({
  getWishlistContext: () => ({ fetchWishlists: vi.fn() })
}));
vi.mock('#lib/features/cloud-backup/CloudBackupState.svelte.ts', () => ({
  getCloudBackupContext: () => mocks.cloud
}));

const mockIsMobilePlatform = vi.hoisted(() => vi.fn(() => false));
vi.mock('#lib/platform.ts', () => ({ isMobilePlatform: mockIsMobilePlatform }));

import { regionalManager } from '#lib/state/regional.svelte.ts';
import WelcomeWizard from '#lib/features/onboarding/WelcomeWizard.svelte';

const radio = (name: RegExp) => screen.getByRole('radio', { name });
const button = (name: RegExp) => screen.getByRole('button', { name });

async function goToStep(step: 2 | 3) {
  for (let next = 2; next <= step; next++) {
    await fireEvent.click(button(/onboarding_continue/));
    await screen.findByText(`onboarding_step_${next}_title`);
  }
}

describe('WelcomeWizard', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockIsMobilePlatform.mockReturnValue(false);
    regionalManager.localCurrency = 'EUR';
    mocks.updateSettings.mockResolvedValue({ ok: true, data: mocks.settings });
    mocks.initDatabase.mockResolvedValue({ ok: true, data: null });
    mocks.applyLanguage.mockResolvedValue(undefined);
    vi.unstubAllEnvs();
    mocks.cloud.restore.mockResolvedValue({ ok: true, data: null });
    mocks.cloud.connect.mockResolvedValue({ ok: true, data: null });
    mocks.cloud.backups = [];
    mocks.cloud.isConnected = false;
  });

  it('starts from the stored settings, with the language of the system', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });

    expect(radio(/Italiano/)).toBeChecked();
    expect(radio(/settings_theme_dark/)).toBeChecked();

    await goToStep(2);
    expect(mocks.updateSettings).toHaveBeenCalledWith({
      language: 'it',
      theme: 'steampunk-dark',
      measureUnit: 'Metric',
      favouriteScale: 'H0',
      powerMethod: 'DC'
    });
  });

  it('applies the language and the theme as soon as they are chosen', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });

    await fireEvent.click(radio(/Deutsch/));
    await fireEvent.click(radio(/settings_theme_light/));

    expect(mocks.applyLanguage).toHaveBeenCalledWith('de');
    expect(mocks.applyTheme).toHaveBeenCalledWith('steampunk-light');
    await waitFor(() => expect(radio(/Deutsch/)).toHaveFocus());

    await goToStep(2);
    expect(mocks.updateSettings).toHaveBeenCalledWith(
      expect.objectContaining({ language: 'de', theme: 'steampunk-light' })
    );
  });

  it('saves the modeling choices and moves the focus to the new step', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(2);

    await fireEvent.click(radio(/^N \(1:160\)/));
    await fireEvent.click(radio(/settings_power_ac/));
    await fireEvent.click(radio(/settings_unit_imperial/));
    await fireEvent.click(button(/onboarding_continue/));
    await screen.findByText('onboarding_step_3_title');

    expect(mocks.updateSettings).toHaveBeenLastCalledWith(
      expect.objectContaining({ favouriteScale: 'N', powerMethod: 'AC', measureUnit: 'Imperial' })
    );
    await waitFor(() => expect(screen.getByText('onboarding_step_3_title')).toHaveFocus());
  });

  it('suggests the currency of the region, and opens the database to save it', async () => {
    regionalManager.localCurrency = 'CHF';
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(2);
    expect(mocks.updateSettings.mock.lastCall?.[0]).not.toHaveProperty('currency');
    expect(radio(/CHF/)).toBeChecked();

    await fireEvent.click(radio(/GBP/));
    await fireEvent.click(button(/onboarding_continue/));
    await screen.findByText('onboarding_step_3_title');
    expect(mocks.initDatabase).toHaveBeenCalledOnce();
    expect(mocks.updateSettings).toHaveBeenLastCalledWith(
      expect.objectContaining({ currency: 'GBP' })
    );
  });

  it('leaves the database closed when the currency stays the same', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);
    expect(mocks.initDatabase).not.toHaveBeenCalled();
  });

  it('stays on the step and tells when the settings cannot be saved', async () => {
    mocks.updateSettings.mockResolvedValue({
      ok: false,
      error: { code: 'UNKNOWN', message: 'disk full' }
    });
    render(WelcomeWizard, { onComplete: vi.fn() });

    await fireEvent.click(button(/onboarding_continue/));

    expect(await screen.findByRole('alert')).toBeInTheDocument();
    expect(screen.getByText('onboarding_step_1_title')).toBeInTheDocument();
  });

  it('starts with an empty collection', async () => {
    const onComplete = vi.fn();
    render(WelcomeWizard, { onComplete });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_skip_start_fresh/));

    expect(onComplete).toHaveBeenCalledOnce();
  });

  it('prepares the database before importing an archive', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_local/));

    expect(await screen.findByText('import.dropzone.title')).toBeInTheDocument();
    expect(mocks.initDatabase).toHaveBeenCalledOnce();

    await fireEvent.click(button(/onboarding_back/));
    expect(await screen.findByText('onboarding_import_drive')).toBeInTheDocument();
  });

  it('tells when the database cannot be prepared, and lets the user try again', async () => {
    mocks.initDatabase.mockResolvedValueOnce({
      ok: false,
      error: { kind: 'database', message: 'locked' }
    });
    vi.spyOn(console, 'error').mockImplementation(() => {});
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_local/));
    expect(await screen.findByRole('alert')).toHaveTextContent('error_toast_database');

    await fireEvent.click(button(/onboarding_import_local/));
    expect(await screen.findByText('import.dropzone.title')).toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('keeps the choices when the user goes back', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(2);
    await fireEvent.click(radio(/^N \(1:160\)/));
    await fireEvent.click(button(/onboarding_continue/));
    await screen.findByText('onboarding_step_3_title');

    await fireEvent.click(button(/onboarding_back/));
    expect(radio(/^N \(1:160\)/)).toBeChecked();
    await fireEvent.click(button(/onboarding_back/));
    expect(await screen.findByText('onboarding_step_1_title')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /onboarding_back/ })).not.toBeInTheDocument();
  });

  it('locks the choices while the database is being prepared', async () => {
    mocks.initDatabase.mockReturnValue(new Promise(() => {}));
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_local/));

    expect(button(/onboarding_import_local/)).toBeDisabled();
    expect(button(/onboarding_skip_start_fresh/)).toBeDisabled();
  });

  it.each([
    { where: 'on mobile', dev: true, mobile: true },
    { where: 'in an app that was built', dev: false, mobile: false }
  ])('does not offer Google Drive $where', async ({ dev, mobile }) => {
    vi.stubEnv('DEV', dev);
    mockIsMobilePlatform.mockReturnValue(mobile);
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    expect(button(/onboarding_import_local/)).toBeInTheDocument();
    expect(screen.queryByText('onboarding_import_drive')).not.toBeInTheDocument();
  });

  it('asks to connect before listing the backups of Google Drive', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_drive/));
    await fireEvent.click(button(/cloud_backup_connect_google/));

    expect(mocks.cloud.connect).toHaveBeenCalledOnce();
  });

  it('says why the account of Google Drive could not be connected', async () => {
    mocks.cloud.connect.mockResolvedValue({
      ok: false,
      error: { kind: 'business_rule', message: 'OAuth rejected' }
    });
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_drive/));
    await fireEvent.click(button(/cloud_backup_connect_google/));

    expect(await screen.findByRole('alert')).toHaveTextContent('OAuth rejected');
  });

  it('completes the welcome and announces the restart after a restore', async () => {
    mocks.cloud.isConnected = true;
    mocks.cloud.backups = [
      {
        id: 'backup-1',
        label: 'Latest Backup',
        createdAt: '2026-05-21T10:00:00Z',
        sizeBytes: 1024,
        sizeFormatted: '1 KB',
        recordCount: 10,
        isInitial: false
      }
    ];
    const onComplete = vi.fn();
    render(WelcomeWizard, { onComplete });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_drive/));
    await fireEvent.click(button(/^cloud_backup_restore$/));
    await fireEvent.input(await screen.findByRole('textbox'), {
      target: { value: 'cloud_backup_restore_confirm_keyword' }
    });
    const confirm = screen.getAllByText('cloud_backup_restore').at(-1);
    await fireEvent.submit(confirm!.closest('form')!);

    expect(await screen.findByText('onboarding_restored_hint')).toBeInTheDocument();
    expect(mocks.cloud.restore).toHaveBeenCalledOnce();
    expect(mocks.updateSettings).toHaveBeenLastCalledWith({ hasCompletedOnboarding: true });
    // The database stays closed until the app starts again
    expect(onComplete).not.toHaveBeenCalled();
  });
});
