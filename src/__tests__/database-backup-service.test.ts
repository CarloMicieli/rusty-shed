import { beforeEach, describe, expect, it, vi } from 'vitest';

const safeInvokeMock = vi.hoisted(() => vi.fn());
vi.mock('#lib/services/tauri.ts', () => ({ safeInvoke: safeInvokeMock }));

import { exportDatabase } from '#lib/services/database-backup.ts';

describe('database backup services', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('exports through the destination-path command argument', async () => {
    const response = { ok: true as const, data: { file_path: '/backups/rusty.sqlite' } };
    safeInvokeMock.mockResolvedValue(response);

    await expect(exportDatabase('/backups/rusty.sqlite')).resolves.toEqual(response);
    expect(safeInvokeMock).toHaveBeenCalledWith('export_database', {
      args: { destination_path: '/backups/rusty.sqlite' }
    });
  });

  it('preserves structured export failures', async () => {
    const response = {
      ok: false as const,
      error: { kind: 'permission_denied' as const, message: 'Denied' }
    };
    safeInvokeMock.mockResolvedValue(response);

    await expect(exportDatabase('/backups/rusty.sqlite')).resolves.toEqual(response);
  });
});
