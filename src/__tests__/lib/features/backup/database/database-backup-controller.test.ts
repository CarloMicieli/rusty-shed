import { beforeEach, describe, expect, it, vi } from 'vitest';

const dialogMocks = vi.hoisted(() => ({
  save: vi.fn()
}));

const serviceMocks = vi.hoisted(() => ({
  exportDatabase: vi.fn()
}));

const toasterMocks = vi.hoisted(() => ({
  success: vi.fn(),
  error: vi.fn()
}));

vi.mock('@tauri-apps/plugin-dialog', () => dialogMocks);
vi.mock('#lib/services/index.ts', () => serviceMocks);
vi.mock('#lib/toaster.ts', () => ({ toaster: toasterMocks }));
vi.mock('#lib/paraglide/messages.js', () => ({
  backup_file_picker_export_title: () => 'Export database',
  backup_export_success: ({ path }: { path: string }) => `Exported ${path}`,
  backup_export_error: ({ error }: { error: string }) => `Export failed: ${error}`
}));

import { DatabaseBackupController } from '#lib/features/backup/database/DatabaseBackupController.svelte.ts';

describe('DatabaseBackupController', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('exports to the selected destination and resets operation state', async () => {
    dialogMocks.save.mockResolvedValue('/backups/rusty.sqlite');
    serviceMocks.exportDatabase.mockResolvedValue({
      ok: true,
      data: { file_path: '/backups/rusty.sqlite' }
    });

    const controller = new DatabaseBackupController();
    await controller.handleExport();

    expect(serviceMocks.exportDatabase).toHaveBeenCalledWith('/backups/rusty.sqlite');
    expect(toasterMocks.success).toHaveBeenCalledWith({
      title: 'Exported /backups/rusty.sqlite'
    });
    expect(controller.isExporting).toBe(false);
    expect(controller.isOperationInProgress).toBe(false);
    expect(controller.error).toBeNull();
  });

  it('does nothing when the export destination dialog is cancelled', async () => {
    dialogMocks.save.mockResolvedValue(null);
    const controller = new DatabaseBackupController();

    await controller.handleExport();

    expect(serviceMocks.exportDatabase).not.toHaveBeenCalled();
    expect(controller.isOperationInProgress).toBe(false);
  });

  it('stores structured export errors and exposes an error toast', async () => {
    dialogMocks.save.mockResolvedValue('/backups/rusty.sqlite');
    serviceMocks.exportDatabase.mockResolvedValue({
      ok: false,
      error: { kind: 'permission_denied', message: 'Permission denied' }
    });
    const controller = new DatabaseBackupController();

    await controller.handleExport();

    expect(controller.error).toBe('Permission denied');
    expect(controller.isOperationInProgress).toBe(false);
    expect(toasterMocks.error).toHaveBeenCalledWith({
      title: 'Export failed: Permission denied'
    });
  });

  it('converts thrown export failures to state and toasts', async () => {
    dialogMocks.save.mockResolvedValue('/backups/rusty.sqlite');
    serviceMocks.exportDatabase.mockRejectedValue(new Error('Disk full'));
    const controller = new DatabaseBackupController();

    await controller.handleExport();

    expect(controller.error).toBe('Disk full');
    expect(controller.isExporting).toBe(false);
  });

  it('blocks concurrent operations', async () => {
    dialogMocks.save.mockResolvedValue('/backups/rusty.sqlite');
    let resolveExport!: (value: { ok: true; data: { file_path: string } }) => void;
    serviceMocks.exportDatabase.mockImplementation(
      () =>
        new Promise<{ ok: true; data: { file_path: string } }>((resolve) => {
          resolveExport = resolve;
        })
    );
    const controller = new DatabaseBackupController();

    const firstExport = controller.handleExport();
    await vi.waitFor(() => expect(controller.isOperationInProgress).toBe(true));
    await controller.handleExport();

    expect(dialogMocks.save).toHaveBeenCalledTimes(1);
    resolveExport({ ok: true, data: { file_path: '/backups/rusty.sqlite' } });
    await firstExport;
  });

  it('clears an existing error', async () => {
    dialogMocks.save.mockResolvedValue('/backups/rusty.sqlite');
    serviceMocks.exportDatabase.mockResolvedValue({
      ok: false,
      error: { kind: 'database', message: 'I/O failure' }
    });
    const controller = new DatabaseBackupController();

    await controller.handleExport();
    expect(controller.error).toBe('I/O failure');

    controller.clearError();
    expect(controller.error).toBeNull();
  });
});
