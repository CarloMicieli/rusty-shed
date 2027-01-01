import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({ openExportFileDialog: vi.fn(), executeExport: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { ExportState } from '#lib/features/backup/export/ExportState.svelte.ts';

const failure = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const path = '/home/user/export.zip';
const written = { archivePath: path, fileSizeBytes: 1024, recordsExported: 42, warnings: [] };

describe('ExportState', () => {
  beforeEach(() => {
    commands.openExportFileDialog.mockReset().mockResolvedValue(path);
    commands.executeExport.mockReset().mockResolvedValue(written);
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('writes the archive where the user wants it', async () => {
    const writing = Promise.withResolvers<typeof written>();
    commands.executeExport.mockReturnValue(writing.promise);
    const state = new ExportState();
    const exporting = state.export();
    await vi.waitFor(() => expect(state.isExporting).toBe(true));
    writing.resolve(written);
    expect(await exporting).toEqual({ ok: true, data: written });
    expect(commands.executeExport).toHaveBeenCalledExactlyOnceWith(path);
    expect(state.isExporting).toBe(false);
  });

  it('writes nothing when the user cancels', async () => {
    commands.openExportFileDialog.mockResolvedValue(null);
    expect(await new ExportState().export()).toEqual({ ok: true, data: null });
    expect(commands.executeExport).not.toHaveBeenCalled();
  });

  it.each([
    ['the destination', commands.openExportFileDialog],
    ['the archive', commands.executeExport]
  ])('returns the failure of %s, and can be tried again', async (_, command) => {
    command.mockRejectedValueOnce(failure);
    const state = new ExportState();
    expect(await state.export()).toMatchObject({ ok: false, error: { kind: 'database' } });
    expect(state.isExporting).toBe(false);
    expect((await state.export()).ok).toBe(true);
  });

  it('tells when a failed export leaves a broken file, until the next one', async () => {
    const state = new ExportState();
    commands.executeExport.mockRejectedValueOnce(failure);
    await state.export();
    expect(state.leftBrokenFile).toBe(false);

    commands.openExportFileDialog.mockResolvedValue('content://downloads/document/18');
    commands.executeExport.mockRejectedValueOnce(failure);
    await state.export();
    expect(state.leftBrokenFile).toBe(true);

    await state.export();
    expect(state.leftBrokenFile).toBe(false);
  });

  it('does one export at a time, also while the dialog is open', async () => {
    const dialog = Promise.withResolvers<string>();
    const writing = Promise.withResolvers<typeof written>();
    commands.openExportFileDialog.mockReturnValue(dialog.promise);
    commands.executeExport.mockReturnValue(writing.promise);
    const state = new ExportState();
    const first = state.export();
    expect(await state.export()).toEqual({ ok: true, data: null });
    dialog.resolve(path);
    await vi.waitFor(() => expect(state.isExporting).toBe(true));
    expect(await state.export()).toEqual({ ok: true, data: null });
    writing.resolve(written);
    await first;
    expect(commands.openExportFileDialog).toHaveBeenCalledOnce();
    expect(commands.executeExport).toHaveBeenCalledOnce();
  });
});
