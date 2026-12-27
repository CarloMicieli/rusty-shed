import { beforeEach, describe, expect, it, vi } from 'vitest';

const events = vi.hoisted(() => ({ listen: vi.fn(), stop: vi.fn() }));
const commands = vi.hoisted(() => ({}) as ReturnType<typeof import('./fixtures').makeCommands>);
vi.mock('@tauri-apps/api/event', () => ({ listen: events.listen }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { CloudBackupState } from '#lib/features/cloud-backup/index.ts';
import type { ConnectivityStatus } from '#lib/bindings.ts';
import { account, answerWith, backup, failure, makeCommands, offline, online } from './fixtures';

Object.assign(commands, makeCommands());

let changeConnectivity: (status: ConnectivityStatus) => void;

const ids = (cloud: CloudBackupState) => cloud.backups?.map(({ id }) => id) ?? null;

async function started() {
  const cloud = new CloudBackupState();
  cloud.start();
  await vi.waitFor(() => expect(cloud.backups).not.toBeNull());
  return cloud;
}

describe('CloudBackupState', () => {
  beforeEach(() => {
    answerWith(commands);
    events.stop.mockReset();
    events.listen.mockReset().mockImplementation(async (_: string, handler) => {
      changeConnectivity = (payload) => handler({ payload });
      return events.stop;
    });
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('asks for nothing until it is started', () => {
    const cloud = new CloudBackupState();
    expect(cloud.connectivity).toBeNull();
    expect(cloud.isConnected).toBe(false);
    for (const command of Object.values(commands)) expect(command).not.toHaveBeenCalled();
    expect(events.listen).not.toHaveBeenCalled();
  });

  it('loads the account and its backups', async () => {
    const cloud = await started();
    expect(cloud.email).toBe('person@example.com');
    expect(cloud.isOnline).toBe(true);
    expect(ids(cloud)).toEqual(['b1']);
  });

  it('asks for no backups without an account or a connection', async () => {
    commands.cloudBackupGetConnectionStatus.mockResolvedValue(account(null));
    const disconnected = new CloudBackupState();
    disconnected.start();
    await vi.waitFor(() => expect(disconnected.isOnline).toBe(true));

    answerWith(commands);
    commands.cloudBackupCheckConnectivity.mockResolvedValue(offline);
    const away = new CloudBackupState();
    away.start();
    await vi.waitFor(() => expect(away.isConnected && away.connectivity).toEqual(offline));
    expect(commands.cloudBackupListBackups).not.toHaveBeenCalled();

    changeConnectivity(online);
    await vi.waitFor(() => expect(ids(away)).toEqual(['b1']));
  });

  it('stops following the connection', async () => {
    const stop = new CloudBackupState().start();
    expect(events.listen.mock.calls[0][0]).toBe('cloud-backup://connectivity-changed');
    stop();
    await vi.waitFor(() => expect(events.stop).toHaveBeenCalledOnce());
  });

  it('ignores a check of the connection that is older than an event', async () => {
    const check = Promise.withResolvers<ConnectivityStatus>();
    commands.cloudBackupCheckConnectivity.mockReturnValue(check.promise);
    const cloud = new CloudBackupState();
    cloud.start();
    await vi.waitFor(() => expect(cloud.isConnected).toBe(true));
    changeConnectivity(offline);
    check.resolve(online);
    await check.promise;
    await Promise.resolve();
    expect(cloud.connectivity).toEqual(offline);
  });

  it('is offline when the connection cannot be checked', async () => {
    commands.cloudBackupCheckConnectivity.mockRejectedValue(failure);
    const cloud = new CloudBackupState();
    cloud.start();
    await vi.waitFor(() => expect(cloud.connectivity?.isOnline).toBe(false));
  });

  it('tells why the account could not be loaded, until it is', async () => {
    commands.cloudBackupGetConnectionStatus.mockRejectedValueOnce(failure);
    const cloud = new CloudBackupState();
    await cloud.loadAccount();
    expect(cloud.error?.kind).toBe('database');

    await cloud.loadAccount();
    expect(cloud.error).toBeNull();
    expect(cloud.isConnected).toBe(true);
  });

  it('keeps the backups and tells why they could not be loaded again', async () => {
    const cloud = await started();
    commands.cloudBackupListBackups.mockRejectedValueOnce(failure);
    await cloud.loadBackups();
    expect(cloud.backupsError?.kind).toBe('database');
    expect(ids(cloud)).toEqual(['b1']);

    await cloud.loadBackups();
    expect(cloud.backupsError).toBeNull();
  });

  it('ignores an older list of backups that arrives last', async () => {
    const cloud = await started();
    const older = Promise.withResolvers<unknown>();
    commands.cloudBackupListBackups.mockReturnValueOnce(older.promise);
    const first = cloud.loadBackups();
    await cloud.loadBackups();
    older.resolve({ backups: [], totalCount: 0 });
    await first;
    expect(ids(cloud)).toEqual(['b1']);
  });

  it('connects an account and loads its backups', async () => {
    commands.cloudBackupGetConnectionStatus.mockResolvedValue(account(null));
    commands.cloudBackupConnectGoogle.mockResolvedValue(account('new@example.com'));
    const cloud = new CloudBackupState();
    cloud.start();
    await vi.waitFor(() => expect(cloud.isOnline).toBe(true));

    const connecting = cloud.connect();
    expect(cloud.accountChange).toBe('connecting');
    expect((await connecting).ok).toBe(true);
    expect(cloud.accountChange).toBeNull();
    expect(cloud.email).toBe('new@example.com');
    await vi.waitFor(() => expect(ids(cloud)).toEqual(['b1']));
  });

  it('forgets the account and its backups, also those that arrive later', async () => {
    const cloud = await started();
    const late = Promise.withResolvers<unknown>();
    commands.cloudBackupListBackups.mockReturnValueOnce(late.promise);
    const loading = cloud.loadBackups();

    expect((await cloud.disconnect()).ok).toBe(true);
    late.resolve({ backups: [backup('b2')], totalCount: 1 });
    await loading;
    expect(cloud.isConnected).toBe(false);
    expect(cloud.email).toBeNull();
    expect(cloud.backups).toBeNull();
  });

  it('backs up, and loads the backups again', async () => {
    const cloud = await started();
    const made = backup('b2', { createdAt: '2026-11-28T09:00:00Z' });
    commands.cloudBackupSyncNow.mockResolvedValue(made);
    commands.cloudBackupListBackups.mockResolvedValue({ backups: [made], totalCount: 1 });

    const backingUp = cloud.backUp();
    expect(cloud.isBackingUp).toBe(true);
    expect((await backingUp).ok).toBe(true);
    expect(cloud.isBackingUp).toBe(false);
    expect(cloud.lastBackupAt).toBe('2026-11-28T09:00:00Z');
    await vi.waitFor(() => expect(ids(cloud)).toEqual(['b2']));
  });

  it('restores with the word that the backend expects', async () => {
    const cloud = await started();
    expect((await cloud.restore('b1')).ok).toBe(true);
    expect(commands.cloudBackupRestore).toHaveBeenCalledExactlyOnceWith({
      backup_id: 'b1',
      confirmation: 'RESTORE'
    });
  });

  it.each([
    ['connect', commands.cloudBackupConnectGoogle, (cloud: CloudBackupState) => cloud.connect()],
    [
      'disconnect',
      commands.cloudBackupDisconnectGoogle,
      (cloud: CloudBackupState) => cloud.disconnect()
    ],
    ['back up', commands.cloudBackupSyncNow, (cloud: CloudBackupState) => cloud.backUp()],
    ['restore', commands.cloudBackupRestore, (cloud: CloudBackupState) => cloud.restore('b1')]
  ] as const)('returns the failure to %s, and changes nothing', async (_, command, run) => {
    const cloud = await started();
    command.mockRejectedValue(failure);
    expect(await run(cloud)).toMatchObject({ ok: false, error: { kind: 'database' } });
    expect(cloud.error).toBeNull();
    expect(cloud.isConnected).toBe(true);
    expect(cloud.accountChange).toBeNull();
    expect(cloud.isBackingUp).toBe(false);
    expect(ids(cloud)).toEqual(['b1']);
  });
});
