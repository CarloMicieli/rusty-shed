import { createContext } from 'svelte';
import type {
  BackupListItem,
  ConnectionStatusResponse,
  ConnectivityStatus
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/CloudBackupService';

/**
 * The Google account, and the backups in its Drive.
 *
 * The root layout keeps it, so a backup that is still running is shown as such after visiting
 * other pages. It asks for nothing until a component calls `start`.
 */
export class CloudBackupState {
  #account = $state.raw<ConnectionStatusResponse | null>(null);
  #connectivity = $state.raw<ConnectivityStatus | null>(null);
  #backups = $state.raw<BackupListItem[] | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #backupsError = $state.raw<NormalizedError | null>(null);
  #accountChange = $state<'connecting' | 'disconnecting' | null>(null);
  #isBackingUp = $state(false);
  #accountRequest = 0;
  #connectivityRequest = 0;
  #backupsRequest = 0;

  get isConnected(): boolean {
    return this.#account?.isConnected ?? false;
  }

  get email(): string | null {
    return this.#account?.email ?? null;
  }

  get lastBackupAt(): string | null {
    return this.#account?.lastSyncAt ?? null;
  }

  /** Null until it is checked for the first time */
  get connectivity(): ConnectivityStatus | null {
    return this.#connectivity;
  }

  get isOnline(): boolean {
    return this.#connectivity?.isOnline ?? false;
  }

  /** Null until they are loaded for the first time */
  get backups(): BackupListItem[] | null {
    return this.#backups;
  }

  /** Why the account could not be loaded */
  get error(): NormalizedError | null {
    return this.#error;
  }

  /** Why the last load of the backups failed. Those of the load before are kept. */
  get backupsError(): NormalizedError | null {
    return this.#backupsError;
  }

  get accountChange(): 'connecting' | 'disconnecting' | null {
    return this.#accountChange;
  }

  get isBackingUp(): boolean {
    return this.#isBackingUp;
  }

  /** Loads everything and follows the connection, until the returned function is called */
  start(): () => void {
    const stop = service.onConnectivityChange((status) => {
      // It is newer than the check that may still be running
      this.#connectivityRequest++;
      this.#setConnectivity(status);
    });
    void this.loadAccount();
    void this.#checkConnectivity();
    return stop;
  }

  async loadAccount(): Promise<void> {
    const request = ++this.#accountRequest;
    const result = await logged('[CloudBackup] Failed to load the account', service.getAccount());
    if (request !== this.#accountRequest) return;

    this.#error = result.ok ? null : result.error;
    if (!result.ok) return;
    this.#account = result.data;
    await this.loadBackups();
  }

  async #checkConnectivity(): Promise<void> {
    const request = ++this.#connectivityRequest;
    const result = await logged(
      '[CloudBackup] Failed to check the connection',
      service.getConnectivity()
    );
    if (request !== this.#connectivityRequest) return;
    this.#setConnectivity(result.ok ? result.data : service.offlineNow());
  }

  #setConnectivity(status: ConnectivityStatus): void {
    this.#connectivity = status;
    // The account can be known before the connection is, and the backups need both
    if (this.#backups === null) void this.loadBackups();
  }

  async loadBackups(): Promise<void> {
    if (!this.isConnected || !this.isOnline) return;

    const request = ++this.#backupsRequest;
    const result = await logged('[CloudBackup] Failed to load the backups', service.getBackups());
    if (request !== this.#backupsRequest) return;
    this.#backupsError = result.ok ? null : result.error;
    if (result.ok) this.#backups = result.data;
  }

  async connect(): Promise<SafeResult<unknown>> {
    this.#accountChange = 'connecting';
    const result = await logged('[CloudBackup] Failed to connect', service.connect());
    this.#accountChange = null;
    if (result.ok) {
      this.#replaceAccount(result.data);
      void this.loadBackups();
    }
    return result;
  }

  async disconnect(): Promise<SafeResult<unknown>> {
    this.#accountChange = 'disconnecting';
    const result = await logged('[CloudBackup] Failed to disconnect', service.disconnect());
    this.#accountChange = null;
    if (result.ok) this.#replaceAccount(null);
    return result;
  }

  /** What is still loading belongs to the account before, and so do its backups */
  #replaceAccount(account: ConnectionStatusResponse | null): void {
    this.#accountRequest++;
    this.#backupsRequest++;
    this.#account = account;
    this.#error = null;
    this.#backups = null;
    this.#backupsError = null;
  }

  async backUp(): Promise<SafeResult<unknown>> {
    this.#isBackingUp = true;
    const result = await logged('[CloudBackup] Failed to back up', service.backUp());
    this.#isBackingUp = false;
    if (result.ok) {
      if (this.#account) this.#account = { ...this.#account, lastSyncAt: result.data.createdAt };
      void this.loadBackups();
    }
    return result;
  }

  /** The app restarts by itself shortly after */
  restore(backupId: string): Promise<SafeResult<unknown>> {
    return logged('[CloudBackup] Failed to restore', service.restore(backupId));
  }
}

export const [getCloudBackupContext, setCloudBackupContext] = createContext<CloudBackupState>();
