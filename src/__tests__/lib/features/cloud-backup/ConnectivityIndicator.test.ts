import { render } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import type { ConnectivityStatus } from '#lib/bindings.ts';

const cloud = vi.hoisted(() => ({ connectivity: null as ConnectivityStatus | null }));
vi.mock('#lib/features/cloud-backup/CloudBackupState.svelte.ts', () => ({
  getCloudBackupContext: () => cloud
}));

import ConnectivityIndicator from '#lib/features/cloud-backup/components/ConnectivityIndicator.svelte';
import * as m from '#lib/paraglide/messages.js';

describe('ConnectivityIndicator', () => {
  it('renders checking state by default', () => {
    cloud.connectivity = null;

    const { getByText } = render(ConnectivityIndicator);

    expect(getByText(m.cloud_backup_connectivity_checking())).toBeTruthy();
  });

  it('renders online status', () => {
    cloud.connectivity = { isOnline: true, checkedAt: new Date().toISOString() };

    const { container, getByText } = render(ConnectivityIndicator);

    expect(getByText(m.cloud_backup_connectivity_online())).toBeTruthy();

    const lastCheckedPrefix = m.cloud_backup_connectivity_last_checked({ timestamp: '' }).trim();
    expect(container.textContent).toContain(lastCheckedPrefix);
  });

  it('renders offline status', () => {
    cloud.connectivity = { isOnline: false, checkedAt: new Date().toISOString() };

    const { container, getByText } = render(ConnectivityIndicator);

    expect(getByText(m.cloud_backup_connectivity_offline())).toBeTruthy();

    const lastCheckedPrefix = m.cloud_backup_connectivity_last_checked({ timestamp: '' }).trim();
    expect(container.textContent).toContain(lastCheckedPrefix);
  });
});
