import { commands, type AppInfo } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export function showMainWindow(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.showMainWindow());
}

export function getAppVersion(): Promise<SafeResult<string>> {
  return safeCmd(() => commands.getAppVersion());
}

/** The version, the authors, the description and the licence of the app */
export function getAppInfo(): Promise<SafeResult<AppInfo>> {
  return safeCmd(() => commands.getAppInfo());
}

/** Whether the system lets the app use the network. Always true on desktop. */
export function hasNetworkAccess(): Promise<SafeResult<boolean>> {
  return safeCmd(() => commands.hasNetworkAccess());
}

/** Opens the settings of Android where the user can give the app access to the network */
export function openNetworkSettings(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.openNetworkSettings());
}

/** Whether the database can be read. It changes nothing in it. */
export function checkDatabase(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.checkDatabase());
}

/** Whether the user already has data. A new installation gets no tables from it. */
export function hasUserRecords(): Promise<SafeResult<boolean>> {
  return safeCmd(() => commands.hasUserRecords());
}

export function getDatabasePath(): Promise<SafeResult<string>> {
  return safeCmd(() => commands.getDatabasePath());
}

/** Opens the database, and brings its tables up to date */
export function initDatabase(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.initDatabase());
}
