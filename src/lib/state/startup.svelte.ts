import {
  checkDatabase,
  getAppVersion,
  getDatabasePath,
  hasUserRecords,
  initDatabase,
  showMainWindow
} from '#lib/services/app-shell.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { mayLackTauriBridge, waitForTauriBridge } from '#lib/tauri-bridge.ts';
import { log } from '#lib/tauri-logger.ts';
import { appState } from './app.svelte';
import { applyLanguage } from './locale.svelte';
import { regionalManager } from './regional.svelte';
import { settingsState } from './settings.svelte';
import { themeState } from './theme.svelte';

/** What the user needs to restore a database that can't be read */
export interface DatabaseFailure {
  /** Null if not even that is known */
  path: string | null;
  /** Why, in the words of the database */
  reason: string;
}

/**
 * Starts the app. A new installation stops at the welcome, and goes on when it is finished. One
 * that has data skips it: the app may have closed right after an import, or lost its settings.
 * Pages query the database as soon as they mount, so they wait for `ready`.
 */
export class AppStartup {
  #phase = $state<'loading' | 'welcome' | 'ready' | 'failed'>('loading');
  #databaseFailure = $state.raw<DatabaseFailure | null>(null);
  readonly #loadData: () => Promise<unknown>;

  /** @param loadData Loads what the pages share, once the database is open */
  constructor(loadData: () => Promise<unknown>) {
    this.#loadData = loadData;
  }

  get phase() {
    return this.#phase;
  }

  /** Only for the phase `failed`, if the database is the cause */
  get databaseFailure(): DatabaseFailure | null {
    return this.#databaseFailure;
  }

  start(): Promise<void> {
    return this.#run(async () => {
      if (mayLackTauriBridge() && !(await waitForTauriBridge())) {
        throw new Error('Tauri bridge did not become ready during startup');
      }

      // Before any other work, so that Android never stays on a blank surface if that is slow
      const shown = await showMainWindow();
      if (!shown.ok) log.warn(`Failed to show the main window: ${shown.error.message}`);
      // The spinner of app.html
      document.getElementById('app-loading')?.remove();

      // The language, the regional format and the theme follow the settings
      await settingsState.initialize();
      await applyLanguage(settingsState.settings.language);
      await regionalManager.init();
      themeState.apply(settingsState.settings.theme);

      // Also before the welcome, which would be in vain
      await this.#require(await checkDatabase());

      if (!settingsState.settings.has_completed_onboarding) {
        if (!(await this.#require(await hasUserRecords()))) {
          this.#phase = 'welcome';
          return;
        }
        await settingsState.markOnboardingCompleted();
      }
      await this.#open();
    });
  }

  finishWelcome(): Promise<void> {
    return this.#run(async () => {
      this.#phase = 'loading';
      await settingsState.markOnboardingCompleted();
      await applyLanguage(settingsState.settings.language);
      await this.#open();
    });
  }

  async #open(): Promise<void> {
    const version = await getAppVersion();
    if (version.ok) appState.setVersion(version.data);

    await this.#require(await initDatabase());

    this.#phase = 'ready';
    await this.#loadData();
  }

  async #require<T>(database: SafeResult<T>): Promise<T> {
    if (database.ok) return database.data;
    const { kind, message } = database.error;
    if (kind === 'database') {
      const path = await getDatabasePath();
      this.#databaseFailure = { path: path.ok ? path.data : null, reason: message };
    }
    throw new Error(message);
  }

  async #run(steps: () => Promise<void>): Promise<void> {
    try {
      await steps();
    } catch (error) {
      log.error(`Startup failed: ${String(error)}`);
      this.#phase = 'failed';
    }
  }
}
