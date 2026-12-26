import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [k, typeof v === 'function' ? () => k : v])
  );
});

const mocks = vi.hoisted(() => ({
  saveOnboardingSettings: vi.fn(),
  safeInvoke: vi.fn(),
  preview: vi.fn(),
  applyLanguage: vi.fn(),
  markOnboardingCompleted: vi.fn(),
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
    isLoading: false,
    isConnecting: false,
    isSyncing: false,
    userEmail: null as string | null,
    error: null as string | null,
    connectGoogle: vi.fn(),
    restoreBackup: vi.fn()
  }
}));

vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({ onDragDropEvent: vi.fn().mockResolvedValue(vi.fn()) })
}));
vi.mock('#lib/services/settings.ts', () => ({
  saveOnboardingSettings: mocks.saveOnboardingSettings
}));
vi.mock('#lib/services/index.ts', () => ({ safeInvoke: mocks.safeInvoke }));
vi.mock('#lib/stores/themeStore.svelte.ts', () => ({ themeState: { preview: mocks.preview } }));
vi.mock('#lib/stores/locale.svelte.ts', () => ({
  applyLanguage: mocks.applyLanguage,
  localeState: { activeLocale: 'it' }
}));
vi.mock('#lib/features/settings/SettingsState.svelte.ts', () => ({
  settingsState: {
    settings: mocks.settings,
    markOnboardingCompleted: mocks.markOnboardingCompleted
  }
}));
vi.mock('#lib/features/collection/CollectionState.svelte.ts', () => ({
  collectionState: { forceRefresh: vi.fn() }
}));
vi.mock('#lib/features/cloud-backup/controllers/cloudBackup.svelte.ts', () => ({
  getCloudBackupController: () => mocks.cloud
}));

const mockIsMobilePlatform = vi.hoisted(() => vi.fn(() => false));
vi.mock('#lib/platform.ts', () => ({ isMobilePlatform: mockIsMobilePlatform }));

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
    mocks.saveOnboardingSettings.mockResolvedValue({ ok: true, data: mocks.settings });
    mocks.safeInvoke.mockResolvedValue({ ok: true, data: undefined });
    mocks.applyLanguage.mockResolvedValue(undefined);
    mocks.markOnboardingCompleted.mockResolvedValue(undefined);
    mocks.cloud.restoreBackup.mockResolvedValue(undefined);
    mocks.cloud.connectGoogle.mockResolvedValue(undefined);
    mocks.cloud.backups = [];
    mocks.cloud.isConnected = false;
  });

  it('starts from the stored settings, with the language of the system', async () => {
    render(WelcomeWizard, { onComplete: vi.fn() });

    expect(radio(/Italiano/)).toBeChecked();
    expect(radio(/settings_theme_dark/)).toBeChecked();

    await goToStep(2);
    expect(mocks.saveOnboardingSettings).toHaveBeenCalledWith({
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
    expect(mocks.preview).toHaveBeenCalledWith('steampunk-light');
    await waitFor(() => expect(radio(/Deutsch/)).toHaveFocus());

    await goToStep(2);
    expect(mocks.saveOnboardingSettings).toHaveBeenCalledWith(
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

    expect(mocks.saveOnboardingSettings).toHaveBeenLastCalledWith(
      expect.objectContaining({ favouriteScale: 'N', powerMethod: 'AC', measureUnit: 'Imperial' })
    );
    await waitFor(() => expect(screen.getByText('onboarding_step_3_title')).toHaveFocus());
  });

  it('stays on the step and tells when the settings cannot be saved', async () => {
    mocks.saveOnboardingSettings.mockResolvedValue({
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
    expect(mocks.safeInvoke).toHaveBeenCalledWith('init_database');

    await fireEvent.click(button(/onboarding_back/));
    expect(await screen.findByText('onboarding_import_drive')).toBeInTheDocument();
  });

  it('locks the choices while the database is being prepared', async () => {
    mocks.safeInvoke.mockReturnValue(new Promise(() => {}));
    render(WelcomeWizard, { onComplete: vi.fn() });
    await goToStep(3);

    await fireEvent.click(button(/onboarding_import_local/));

    expect(button(/onboarding_import_local/)).toBeDisabled();
    expect(button(/onboarding_skip_start_fresh/)).toBeDisabled();
  });

  it('does not offer Google Drive on mobile', async () => {
    mockIsMobilePlatform.mockReturnValue(true);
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

    expect(mocks.cloud.connectGoogle).toHaveBeenCalledOnce();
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
    expect(mocks.cloud.restoreBackup).toHaveBeenCalledOnce();
    expect(mocks.markOnboardingCompleted).toHaveBeenCalledOnce();
    // The database stays closed until the app starts again
    expect(onComplete).not.toHaveBeenCalled();
  });
});
