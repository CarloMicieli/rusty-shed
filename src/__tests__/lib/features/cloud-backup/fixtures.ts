import type { BackupListItem, ConnectionStatusResponse } from '#lib/bindings.ts';
import { vi } from 'vitest';

export const makeCommands = () => ({
  cloudBackupGetConnectionStatus: vi.fn(),
  cloudBackupConnectGoogle: vi.fn(),
  cloudBackupDisconnectGoogle: vi.fn(),
  cloudBackupCheckConnectivity: vi.fn(),
  cloudBackupSyncNow: vi.fn(),
  cloudBackupListBackups: vi.fn(),
  cloudBackupRestore: vi.fn()
});

export const online = { isOnline: true, checkedAt: '2026-11-27T18:00:00Z' };
export const offline = { isOnline: false, checkedAt: '2026-11-27T18:10:00Z' };
export const failure = { DatabaseError: { message: 'locked', error_id: 'e-1' } };

export const account = (email: string | null = 'person@example.com'): ConnectionStatusResponse => ({
  isConnected: email !== null,
  email,
  connectedAt: null,
  lastSyncAt: null
});

export const backup = (id: string, changes: Partial<BackupListItem> = {}): BackupListItem => ({
  id,
  label: `Backup ${id}`,
  createdAt: '2026-11-27T18:00:00Z',
  sizeBytes: 1024,
  sizeFormatted: '1 KB',
  recordCount: 12,
  isInitial: false,
  ...changes
});

/** An account that is connected and online, with these backups */
export function answerWith(
  commands: ReturnType<typeof makeCommands>,
  backups: BackupListItem[] = [backup('b1')]
) {
  for (const command of Object.values(commands)) command.mockReset().mockResolvedValue(null);
  commands.cloudBackupGetConnectionStatus.mockResolvedValue(account());
  commands.cloudBackupCheckConnectivity.mockResolvedValue(online);
  commands.cloudBackupListBackups.mockResolvedValue({ backups, totalCount: backups.length });
}
