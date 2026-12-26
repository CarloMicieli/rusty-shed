import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const controller = vi.hoisted(() => ({
  isConnected: false,
  isOnline: true,
  isLoading: false,
  isConnecting: false,
  isSyncing: false,
  syncProgress: 0,
  syncStatusMessage: '',
  userEmail: null as string | null,
  lastSyncAt: null as string | null,
  error: null as string | null,
  backups: [] as unknown[],
  connectGoogle: vi.fn().mockResolvedValue(undefined),
  disconnectGoogle: vi.fn().mockResolvedValue(undefined),
  syncNow: vi.fn().mockResolvedValue(undefined),
  clearError: vi.fn()
}));

vi.mock('#lib/features/cloud-backup/controllers/cloudBackup.svelte.ts', () => ({
  getCloudBackupController: () => controller
}));

import CloudBackupSection from '#lib/features/cloud-backup/components/CloudBackupSection.svelte';

describe('CloudBackupSection', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    Object.assign(controller, { isConnected: false, userEmail: null, error: null, backups: [] });
  });

  it('offers only to connect while no account is connected', async () => {
    render(CloudBackupSection);

    expect(screen.queryByRole('button', { name: 'Sync Now' })).not.toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'Connect Google Drive' }));
    expect(controller.connectGoogle).toHaveBeenCalledOnce();
  });

  it('shows the account, the last backup and the actions once connected', async () => {
    Object.assign(controller, { isConnected: true, userEmail: 'person@example.com' });
    render(CloudBackupSection);

    expect(screen.getByText('Connected as person@example.com')).toBeInTheDocument();
    expect(screen.getByText('Never synced')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'Sync Now' }));
    expect(controller.syncNow).toHaveBeenCalledOnce();
    await fireEvent.click(screen.getByRole('button', { name: 'Disconnect' }));
    expect(controller.disconnectGoogle).toHaveBeenCalledOnce();
  });

  it('shows an error once and lets it be dismissed', async () => {
    controller.error = 'OAuth rejected';
    render(CloudBackupSection);

    expect(screen.getAllByText('OAuth rejected')).toHaveLength(1);
    await fireEvent.click(screen.getByRole('button', { name: 'Dismiss' }));
    expect(controller.clearError).toHaveBeenCalledOnce();
  });

  it('asks before restoring a backup', async () => {
    Object.assign(controller, {
      isConnected: true,
      userEmail: 'person@example.com',
      backups: [
        {
          id: 'b1',
          label: 'Monday backup',
          createdAt: '2026-11-27T18:00:00Z',
          sizeFormatted: '24 MB',
          recordCount: 12,
          isInitial: false
        }
      ]
    });
    render(CloudBackupSection);

    await fireEvent.click(screen.getByRole('button', { name: 'Restore' }));
    expect(await screen.findByRole('alertdialog')).toHaveTextContent('Monday backup');
  });
});
