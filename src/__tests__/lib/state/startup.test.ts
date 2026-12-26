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
const PREFERENCES = ['window', 'settings', 'language', 'region', 'theme'];

describe('AppStartup', () => {
  let startup: AppStartup;
  let phaseWhileLoading: string | undefined;

  beforeEach(() => {
    vi.clearAllMocks();
    calls.length = 0;
    phaseWhileLoading = undefined;
    settingsState.settings.has_completed_onboarding = true;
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

    expect(calls).toEqual([...PREFERENCES, 'database', 'data']);
    expect(phaseWhileLoading).toBe('ready');
    expect(startup.phase).toBe('ready');
    expect(mocks.appState.setVersion).toHaveBeenCalledWith('1.2.3');
  });

  it('stops a new installation at the welcome, then goes on in the same way', async () => {
    settingsState.settings.has_completed_onboarding = false;

    await startup.start();
    expect(startup.phase).toBe('welcome');
    expect(calls).toEqual(PREFERENCES);

    calls.length = 0;
    const finished = startup.finishWelcome();
    expect(startup.phase).toBe('loading');
    await finished;

    expect(calls).toEqual(['welcome completed', 'language', 'version', 'database', 'data']);
    expect(startup.phase).toBe('ready');
  });

  it.each([
    ['the settings', settingsState.initialize],
    ['the language', mocks.applyLanguage],
    ['the regional format', mocks.regionalManager.init],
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
