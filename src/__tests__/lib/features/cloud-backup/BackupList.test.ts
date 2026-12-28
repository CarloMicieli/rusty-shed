import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const cloud = vi.hoisted(() => ({
  isConnected: true,
  isOnline: true,
  connectivity: { isOnline: true, checkedAt: '2026-11-27T18:00:00Z' } as unknown,
  backups: null as unknown[] | null,
  backupsError: null as unknown,
  loadBackups: vi.fn()
}));
vi.mock('#lib/features/cloud-backup/CloudBackupState.svelte.ts', () => ({
  getCloudBackupContext: () => cloud
}));

import BackupList from '#lib/features/cloud-backup/components/BackupList.svelte';
import { backup } from './fixtures';

const initial = { ...cloud };
const empty = /No backups found/;

function show(changes: Partial<typeof cloud>) {
  Object.assign(cloud, changes);
  return render(BackupList, { onRestored: vi.fn() });
}

describe('BackupList', () => {
  beforeEach(() => {
    Object.assign(cloud, initial);
    cloud.loadBackups.mockReset();
  });

  it('asks to connect first', () => {
    show({ isConnected: false });
    expect(screen.getByText(/Connect to Google Drive to view/)).toBeInTheDocument();
  });

  it('says that the app is offline before anything about the backups', () => {
    show({ isOnline: false, connectivity: { isOnline: false }, backups: [backup('b1')] });
    expect(screen.getByText(/You're offline/)).toBeInTheDocument();
    expect(screen.queryByRole('listitem')).not.toBeInTheDocument();
  });

  it('says that there are none only once that is known', () => {
    const { unmount } = show({ backups: null });
    expect(screen.queryByText(empty)).not.toBeInTheDocument();
    unmount();
    show({ backups: [] });
    expect(screen.getByText(empty)).toBeInTheDocument();
  });

  it('shows the backups', () => {
    show({ backups: [backup('b1', { recordCount: 1, isInitial: true }), backup('b2')] });
    expect(screen.getByText('2 backups')).toBeInTheDocument();
    const [first, second] = screen.getAllByRole('listitem');
    expect(first).toHaveTextContent(/Initial.*1 KB.*1 record/);
    expect(second).toHaveTextContent('12 records');
    expect(second).not.toHaveTextContent('Initial');
  });

  it('says why they could not be loaded, keeps the old ones and tries again', async () => {
    show({ backups: [backup('b1')], backupsError: { kind: 'database', message: 'locked' } });
    const alert = screen.getByRole('alert');
    expect(alert).toHaveTextContent("The database can't be read or changed.");
    expect(screen.getByRole('listitem')).toBeInTheDocument();
    await fireEvent.click(alert.querySelector('button')!);
    expect(cloud.loadBackups).toHaveBeenCalledOnce();
  });
});
