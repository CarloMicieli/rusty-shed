import {
  commands,
  DEFAULT_CATALOGUE_BASE_URL,
  type UpdateSettingsInput_Deserialize,
  type UserSettings_Serialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/safe-cmd.ts';

/** Where the models are read from, unless the user chose another address */
export function getDefaultCatalogueBaseUrl(): string {
  return DEFAULT_CATALOGUE_BASE_URL;
}

export function getSettings(): Promise<SafeResult<UserSettings_Serialize>> {
  return safeCmd(() => commands.getSettings());
}

/** Reads the settings, creating them on the first run */
export function initializeSettings(): Promise<SafeResult<UserSettings_Serialize>> {
  return safeCmd(() => commands.initializeSettings());
}

/** Saves the settings that are given, and returns all of them */
export function updateSettings(
  input: UpdateSettingsInput_Deserialize
): Promise<SafeResult<UserSettings_Serialize>> {
  return safeCmd(() => commands.updateSettings(input));
}

/** The locale of the operating system, such as `it-IT`, when it is known */
export function getSystemLocale(): Promise<SafeResult<string | null>> {
  return safeCmd(() => commands.getLocale());
}
