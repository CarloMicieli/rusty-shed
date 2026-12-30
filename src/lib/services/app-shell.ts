import { commands } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export function showMainWindow(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.showMainWindow());
}

export function getAppVersion(): Promise<SafeResult<string>> {
  return safeCmd(() => commands.getAppVersion());
}

/** Whether the database can be read. It changes nothing in it. */
export function checkDatabase(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.checkDatabase());
}

export function getDatabasePath(): Promise<SafeResult<string>> {
  return safeCmd(() => commands.getDatabasePath());
}

/** Opens the database, and brings its tables up to date */
export function initDatabase(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.initDatabase());
}
