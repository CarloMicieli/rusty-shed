import { isMobilePlatform } from '#lib/platform.ts';

/**
 * Whether the app offers the backup to Google Drive.
 *
 * Its setup isn't finished, so only `pnpm tauri dev` shows it, and no app that was built. To
 * release it, only the check of the platform stays: it works only on desktop.
 */
export function isCloudBackupAvailable(): boolean {
  return import.meta.env.DEV && !isMobilePlatform();
}
