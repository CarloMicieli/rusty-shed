import type { UserSettings_Serialize } from '#lib/bindings.ts';
import { initDatabase } from '#lib/services/app-shell.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import { settingsState } from '#lib/state/settings.svelte.ts';
import { SCALES } from '#lib/utils/enum-options.ts';
import type { OnboardingConfig } from './types';

/** Starts from the stored settings, whose language is the one of the system on a first run */
function toConfig(settings: UserSettings_Serialize): OnboardingConfig {
  return {
    language: settings.language,
    theme: settings.theme,
    measureUnit: settings.measureUnit,
    currency: regionalManager.localCurrency,
    favouriteScale: SCALES.find((scale) => scale === settings.favouriteScale) ?? 'H0',
    powerMethod: settings.powerMethod
  };
}

/** The steps of the welcome, and what the user has chosen in them. The wizard creates it. */
export class OnboardingState {
  config = $state(toConfig(settingsState.settings));
  #step = $state<1 | 2 | 3>(1);
  #isBusy = $state(false);

  get step(): 1 | 2 | 3 {
    return this.#step;
  }

  get isBusy(): boolean {
    return this.#isBusy;
  }

  /** Saves the choices, and goes to the next step once they are saved */
  async continue(): Promise<SafeResult<unknown>> {
    this.#isBusy = true;
    const result = await this.#save();
    this.#isBusy = false;
    if (result.ok) this.#step = this.#step === 1 ? 2 : 3;
    return result;
  }

  async #save(): Promise<SafeResult<unknown>> {
    const { currency, ...config } = $state.snapshot(this.config);
    // The first step doesn't show the currency yet
    if (this.#step === 1) return settingsState.update(config);
    if (currency !== settingsState.settings.currency) {
      // The currency can't change while there are purchases, and the database tells
      const opened = await initDatabase();
      if (!opened.ok) return opened;
    }
    return settingsState.update({ ...config, currency });
  }

  back(): void {
    this.#step = this.#step === 3 ? 2 : 1;
  }

  /** The app creates its tables after the welcome, but an import needs them now */
  async prepareImport(): Promise<SafeResult<unknown>> {
    this.#isBusy = true;
    const result = await logged('[Onboarding] Failed to open the database', initDatabase());
    this.#isBusy = false;
    return result;
  }

  /** For a restore, after which the app restarts by itself: it must not start here again */
  complete(): Promise<SafeResult<unknown>> {
    return settingsState.update({ hasCompletedOnboarding: true });
  }
}
