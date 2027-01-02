import { beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => {
  const calls: string[] = [];
  const step = (name: string) => vi.fn(async (): Promise<unknown> => void calls.push(name));
  return {
    calls,
    step,
    commands: {
      showMainWindow: step('window'),
      getAppVersion: step('version'),
      checkDatabase: step('check'),
      hasUserRecords: vi.fn(),
      getDatabasePath: vi.fn(),
      initDatabase: step('database')
    },
    settingsState: {
      settings: { language: 'it', theme: 'steampunk-dark', has_completed_onboarding: true },
      initialize: step('settings'),
      markOnboardingCompleted: step('welcome completed')
    },
    applyLanguage: step('language'),
    regionalManager: { init: step('region') },
    themeState: { apply: step('theme') },
    appState: { setVersion: vi.fn() },
    bridge: { mayLackTauriBridge: vi.fn(), waitForTauriBridge: vi.fn() },
    log: { warn: vi.fn(), error: vi.fn() }
  };
});

vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands: mocks.commands }));
vi.mock('#lib/tauri-bridge.ts', () => mocks.bridge);
vi.mock('#lib/tauri-logger.ts', () => ({ log: mocks.log }));
vi.mock('#lib/state/app.svelte.ts', () => ({ appState: mocks.appState }));
vi.mock('#lib/state/locale.svelte.ts', () => ({ applyLanguage: mocks.applyLanguage }));
vi.mock('#lib/state/regional.svelte.ts', () => ({ regionalManager: mocks.regionalManager }));
vi.mock('#lib/state/settings.svelte.ts', () => ({ settingsState: mocks.settingsState }));
vi.mock('#lib/state/theme.svelte.ts', () => ({ themeState: mocks.themeState }));

import { AppStartup } from '#lib/state/startup.svelte.ts';

const { calls, commands, settingsState } = mocks;
const failure = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const FIRST_STEPS = ['window', 'settings', 'language', 'region', 'theme', 'check'];

describe('AppStartup', () => {
  let startup: AppStartup;
  let phaseWhileLoading: string | undefined;

  beforeEach(() => {
    vi.clearAllMocks();
    calls.length = 0;
    phaseWhileLoading = undefined;
    settingsState.settings.has_completed_onboarding = true;
    commands.hasUserRecords.mockResolvedValue(false);
    mocks.bridge.mayLackTauriBridge.mockReturnValue(false);
    startup = new AppStartup(async () => {
      calls.push('data');
      phaseWhileLoading = startup.phase;
    });
  });

  it('starts an existing installation, showing the pages once the database is open', async () => {
    expect(startup.phase).toBe('loading');
    commands.getAppVersion.mockResolvedValueOnce('1.2.3');

    await startup.start();

    expect(calls).toEqual([...FIRST_STEPS, 'database', 'data']);
    expect(commands.hasUserRecords).not.toHaveBeenCalled();
    expect(phaseWhileLoading).toBe('ready');
    expect(startup.phase).toBe('ready');
    expect(mocks.appState.setVersion).toHaveBeenCalledWith('1.2.3');
  });

  it('stops a new installation at the welcome, then goes on in the same way', async () => {
    settingsState.settings.has_completed_onboarding = false;

    await startup.start();
    expect(startup.phase).toBe('welcome');
    expect(calls).toEqual(FIRST_STEPS);

    calls.length = 0;
    const finished = startup.finishWelcome();
    expect(startup.phase).toBe('loading');
    await finished;

    expect(calls).toEqual(['welcome completed', 'language', 'version', 'database', 'data']);
    expect(startup.phase).toBe('ready');
  });

  it('skips the welcome when there is data, and does not ask again', async () => {
    settingsState.settings.has_completed_onboarding = false;
    commands.hasUserRecords.mockResolvedValue(true);

    await startup.start();

    expect(calls).toEqual([...FIRST_STEPS, 'welcome completed', 'version', 'database', 'data']);
    expect(startup.phase).toBe('ready');
  });

  it('does not offer the welcome when it is not known whether there is data', async () => {
    settingsState.settings.has_completed_onboarding = false;
    commands.getDatabasePath.mockResolvedValue('/data/database.sqlite');
    commands.hasUserRecords.mockRejectedValueOnce(failure);

    await startup.start();

    expect(startup.phase).toBe('failed');
    expect(startup.databaseFailure).toEqual({ path: '/data/database.sqlite', reason: 'locked' });
  });

  it.each([
    ['the settings', settingsState.initialize],
    ['the language', mocks.applyLanguage],
    ['the regional format', mocks.regionalManager.init],
    ['the check of the database', commands.checkDatabase],
    ['the database', commands.initDatabase]
  ])('fails and logs it when a start breaks at %s', async (_, step) => {
    step.mockRejectedValueOnce(failure);

    await startup.start();

    expect(startup.phase).toBe('failed');
    expect(calls).not.toContain('data');
    expect(mocks.log.error).toHaveBeenCalledOnce();
  });

  it.each([
    ['the completed welcome', settingsState.markOnboardingCompleted],
    ['the database', commands.initDatabase]
  ])('fails and logs it when the end of the welcome breaks at %s', async (_, step) => {
    step.mockRejectedValueOnce(failure);

    await startup.finishWelcome();

    expect(startup.phase).toBe('failed');
    expect(calls).not.toContain('data');
    expect(mocks.log.error).toHaveBeenCalledOnce();
  });

  it('says in the log why the database did not open', async () => {
    commands.initDatabase.mockRejectedValueOnce(failure);
    await startup.start();
    expect(mocks.log.error).toHaveBeenCalledWith(expect.stringContaining('locked'));
  });

  it.each([
    ['is not one', commands.checkDatabase],
    ['is damaged further on', commands.initDatabase]
  ])('tells where the database is when it %s', async (_, step) => {
    commands.getDatabasePath.mockResolvedValue('/data/database.sqlite');
    step.mockRejectedValueOnce(failure);
    await startup.start();
    expect(startup.phase).toBe('failed');
    expect(startup.databaseFailure).toEqual({ path: '/data/database.sqlite', reason: 'locked' });
  });

  it('does not offer the welcome over a database that cannot be read', async () => {
    settingsState.settings.has_completed_onboarding = false;
    commands.getDatabasePath.mockRejectedValue(failure);
    commands.checkDatabase.mockRejectedValueOnce(failure);
    await startup.start();
    expect(startup.phase).toBe('failed');
    expect(startup.databaseFailure).toEqual({ path: null, reason: 'locked' });
  });

  it('does not blame the database for another failure', async () => {
    settingsState.initialize.mockRejectedValueOnce(failure);
    await startup.start();
    expect(startup.databaseFailure).toBeNull();
  });

  it('fails when the data cannot be loaded', async () => {
    startup = new AppStartup(() => Promise.reject(new Error('no data')));
    await startup.start();
    expect(startup.phase).toBe('failed');
  });

  it('goes on without the window or the version', async () => {
    commands.showMainWindow.mockRejectedValueOnce(failure);
    commands.getAppVersion.mockRejectedValueOnce(failure);

    await startup.start();

    expect(startup.phase).toBe('ready');
    expect(mocks.log.warn).toHaveBeenCalledOnce();
    expect(mocks.appState.setVersion).not.toHaveBeenCalled();
  });

  it.each([
    [true, 'ready'],
    [false, 'failed']
  ])('waits for the bridge to Tauri; when it comes is %s, the app is %s', async (came, phase) => {
    mocks.bridge.mayLackTauriBridge.mockReturnValue(true);
    mocks.bridge.waitForTauriBridge.mockResolvedValue(came);

    await startup.start();

    expect(startup.phase).toBe(phase);
    expect(calls.includes('window')).toBe(came);
  });
});
