import { getAppVersion, initDatabase, showMainWindow } from '#lib/services/app-shell.ts';
import { mayLackTauriBridge, waitForTauriBridge } from '#lib/tauri-bridge.ts';
import { log } from '#lib/tauri-logger.ts';
import { appState } from './app.svelte';
import { applyLanguage } from './locale.svelte';
import { regionalManager } from './regional.svelte';
import { settingsState } from './settings.svelte';
import { themeState } from './theme.svelte';

/**
 * Starts the app. A new installation stops at the welcome, and goes on when it is finished.
 * Pages query the database as soon as they mount, so they wait for `ready`.
 */
export class AppStartup {
  #phase = $state<'loading' | 'welcome' | 'ready' | 'failed'>('loading');
  readonly #loadData: () => Promise<unknown>;

  /** @param loadData Loads what the pages share, once the database is open */
  constructor(loadData: () => Promise<unknown>) {
    this.#loadData = loadData;
  }

  get phase() {
    return this.#phase;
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

      if (settingsState.settings.has_completed_onboarding) await this.#open();
      else this.#phase = 'welcome';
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

    const database = await initDatabase();
    if (!database.ok) throw new Error(database.error.message);

    this.#phase = 'ready';
    await this.#loadData();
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
