import { listen } from '@tauri-apps/api/event';
import {
  commands,
  type BackupListItem,
  type ConnectionStatusResponse,
  type ConnectivityStatus
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged, safeCmd } from '#lib/shared/services/index.ts';

export function getAccount(): Promise<SafeResult<ConnectionStatusResponse>> {
  return safeCmd(() => commands.cloudBackupGetConnectionStatus());
}

/** Opens the browser, and answers when the user has signed in there */
export function connect(): Promise<SafeResult<ConnectionStatusResponse>> {
  return safeCmd(() => commands.cloudBackupConnectGoogle());
}

export function disconnect(): Promise<SafeResult<null>> {
  return safeCmd(() => commands.cloudBackupDisconnectGoogle());
}

export function getConnectivity(): Promise<SafeResult<ConnectivityStatus>> {
  return safeCmd(() => commands.cloudBackupCheckConnectivity());
}

/** What a check that failed amounts to */
export function offlineNow(): ConnectivityStatus {
  return { isOnline: false, checkedAt: new Date().toISOString() };
}

export function getBackups(): Promise<SafeResult<BackupListItem[]>> {
  return safeCmd(async () => (await commands.cloudBackupListBackups()).backups);
}

export function backUp(): Promise<SafeResult<BackupListItem>> {
  return safeCmd(() => commands.cloudBackupSyncNow());
}

/** Replaces the database. The app closes it, and restarts by itself shortly after. */
export function restore(backupId: string): Promise<SafeResult<null>> {
  // The backend wants the word that the user typed, which is the same in every language
  return safeCmd(() =>
    commands.cloudBackupRestore({ backup_id: backupId, confirmation: 'RESTORE' })
  );
}

/** Calls the handler when the connection to the internet is lost or found again */
export function onConnectivityChange(handler: (status: ConnectivityStatus) => void): () => void {
  const listening = logged(
    '[CloudBackup] Failed to follow the connection',
    safeCmd(() =>
      listen<ConnectivityStatus>('cloud-backup://connectivity-changed', ({ payload }) =>
        handler(payload)
      )
    )
  );
  return () => void listening.then((result) => result.ok && result.data());
}
