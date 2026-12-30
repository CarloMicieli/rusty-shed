import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const exporter = vi.hoisted(() => ({ isExporting: false, export: vi.fn() }));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('#lib/features/backup/export/ExportState.svelte.ts', () => ({
  getExportContext: () => exporter
}));
vi.mock('#lib/features/backup/import/components/ImportDrawer.svelte', () => ({
  default: function ImportDrawerStub() {}
}));

import ExportArchiveSection from '#lib/features/backup/export/components/ExportArchiveSection.svelte';

async function exportWith(result: unknown) {
  exporter.export.mockResolvedValue(result);
  render(ExportArchiveSection);
  await fireEvent.click(screen.getByRole('button', { name: 'Export data' }));
  await waitFor(() => expect(exporter.export).toHaveBeenCalledOnce());
}

describe('ExportArchiveSection', () => {
  beforeEach(() => {
    exporter.isExporting = false;
    vi.clearAllMocks();
  });

  it('says where the archive is', async () => {
    await exportWith({ ok: true, data: { archivePath: '/home/user/export.zip' } });
    await waitFor(() =>
      expect(toaster.success).toHaveBeenCalledWith({
        title: 'Archive exported successfully to /home/user/export.zip'
      })
    );
  });

  it('says why there is no archive', async () => {
    await exportWith({ ok: false, error: { kind: 'database', message: 'locked' } });
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledWith({
        title: "Failed to export archive: The database can't be read or changed."
      })
    );
  });

  it('says nothing when the user cancels', async () => {
    await exportWith({ ok: true, data: null });
    expect(toaster.success).not.toHaveBeenCalled();
    expect(toaster.error).not.toHaveBeenCalled();
  });

  it('offers neither an export nor an import while one is running', () => {
    exporter.isExporting = true;
    render(ExportArchiveSection);
    expect(screen.getByRole('button', { name: 'Exporting...' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Import data' })).toBeDisabled();
  });
});
