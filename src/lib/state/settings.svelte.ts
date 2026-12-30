import type { UpdateSettingsInput_Deserialize, UserSettings_Serialize } from '#lib/bindings.ts';
import {
  getDefaultCatalogueBaseUrl,
  getSettings,
  initializeSettings,
  updateSettings
} from '#lib/services/settings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { log } from '#lib/tauri-logger.ts';

type Settings = UserSettings_Serialize;

/**
 * The settings of the user, for the whole app. Everything reads and saves them here, so that a
 * change is seen everywhere at once.
 */
export class SettingsState {
  settings = $state<Settings>({
    currency: 'EUR',
    language: 'en',
    theme: 'steampunk-dark',
    measureUnit: 'Metric',
    favouriteScale: '',
    powerMethod: 'DC',
    has_completed_onboarding: false,
    catalogueBaseUrl: '',
    developerMode: false
  });

  /** Where the models are read from, unless the user chose another address */
  get defaultCatalogueBaseUrl(): string {
    return getDefaultCatalogueBaseUrl();
  }

  /** Reads the settings again */
  load(): Promise<SafeResult<Settings>> {
    return this.#keep('load', getSettings());
  }

  /** Saves the settings that are given; the others stay as they are */
  update(input: UpdateSettingsInput_Deserialize): Promise<SafeResult<Settings>> {
    return this.#keep('update', updateSettings(input));
  }

  /** Reads the settings when the app starts, which can't go on without them */
  async initialize(): Promise<void> {
    const result = await this.#keep('initialize', initializeSettings());
    if (!result.ok) throw new Error(result.error.message);
  }

  async markOnboardingCompleted(): Promise<void> {
    const result = await this.update({ hasCompletedOnboarding: true });
    if (!result.ok) throw new Error(result.error.message);
  }

  /** Keeps what the backend returns; a failure leaves the settings as they were */
  async #keep(
    action: string,
    request: Promise<SafeResult<Settings>>
  ): Promise<SafeResult<Settings>> {
    const result = await request;
    if (result.ok) this.settings = result.data;
    else log.error(`Failed to ${action} the settings: ${result.error.message}`);
    return result;
  }
}

export const settingsState = new SettingsState();
