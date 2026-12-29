import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { DragDropEvent } from '@tauri-apps/api/webviewWindow';

const native = vi.hoisted(() => ({ open: vi.fn(), onDragDropEvent: vi.fn(), stop: vi.fn() }));
const commands = vi.hoisted(() => ({
  analyzeImportPackage: vi.fn(),
  getImportPreview: vi.fn(),
  executeImport: vi.fn(),
  cancelImportSession: vi.fn()
}));
const log = vi.hoisted(() => ({ error: vi.fn() }));
vi.mock('#lib/tauri-logger.ts', () => ({ log }));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: native.open }));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: async () => '/home/user' }));
vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({ onDragDropEvent: native.onDragDropEvent })
}));

import { ImportState } from '#lib/features/backup/import/ImportState.svelte.ts';

const path = '/home/user/backup.zip';
const preview = { sessionId: 's1', canImport: true };
const result = { sessionId: 's1', status: 'success' };
const failure = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const ended = () => commands.cancelImportSession.mock.calls.map(([args]) => args.sessionId);

async function previewed() {
  const state = new ImportState();
  await state.read(path);
  expect(state.preview).toEqual(preview);
  return state;
}

describe('ImportState', () => {
  beforeEach(() => {
    commands.analyzeImportPackage.mockReset().mockResolvedValue({ sessionId: 's1' });
    commands.getImportPreview.mockReset().mockResolvedValue(preview);
    commands.executeImport.mockReset().mockResolvedValue(result);
    commands.cancelImportSession.mockReset().mockResolvedValue({});
    native.open.mockReset().mockResolvedValue(path);
    native.stop.mockReset();
    native.onDragDropEvent.mockReset().mockResolvedValue(native.stop);
    log.error.mockReset();
  });

  it('reads the archive that the user chooses', async () => {
    const state = new ImportState();
    const choosing = state.choose('Archive');
    expect(state.isChoosing).toBe(true);
    await choosing;
    expect(native.open).toHaveBeenCalledWith({
      multiple: false,
      defaultPath: '/home/user',
      filters: [{ name: 'Archive', extensions: ['zip', 'tar.gz', 'tgz'] }]
    });
    expect(commands.analyzeImportPackage).toHaveBeenCalledWith({ filePath: path });
    expect(commands.getImportPreview).toHaveBeenCalledWith({ sessionId: 's1' });
    expect(state.preview).toEqual(preview);
    expect(state.isChoosing || state.isReading).toBe(false);
  });

  it('opens one dialog at a time, and reads nothing when it is cancelled', async () => {
    native.open.mockResolvedValue(null);
    const state = new ImportState();
    await Promise.all([state.choose('Archive'), state.choose('Archive')]);
    expect(native.open).toHaveBeenCalledOnce();
    expect(commands.analyzeImportPackage).not.toHaveBeenCalled();
    expect(state.isChoosing).toBe(false);
  });

  it('tells why the dialog did not open', async () => {
    native.open.mockRejectedValue(new Error('no portal'));
    const state = new ImportState();
    await state.choose('Archive');
    expect(state.error?.message).toBe('no portal');
  });

  it('reads a file that is dropped, until that is stopped', async () => {
    const state = new ImportState();
    const stop = state.readDropped();
    const handler = native.onDragDropEvent.mock.calls[0][0];
    const send = (payload: Partial<DragDropEvent>) => handler({ payload });

    send({ type: 'leave' });
    send({ type: 'drop', paths: [] });
    expect(state.isReading).toBe(false);

    send({ type: 'drop', paths: [path, '/other.zip'] });
    expect(state.isReading).toBe(true);
    send({ type: 'drop', paths: ['/other.zip'] });
    await vi.waitFor(() => expect(state.preview).toEqual(preview));
    expect(commands.analyzeImportPackage).toHaveBeenCalledExactlyOnceWith({ filePath: path });

    stop();
    send({ type: 'drop', paths: ['/other.zip'] });
    expect(state.isReading).toBe(false);
    await vi.waitFor(() => expect(native.stop).toHaveBeenCalledOnce());
  });

  it.each([
    ['read', commands.analyzeImportPackage],
    ['checked', commands.getImportPreview]
  ])('tells why the archive could not be %s, until the next one', async (_, command) => {
    command.mockRejectedValueOnce(failure);
    const state = new ImportState();
    await state.read(path);
    expect(state.error?.kind).toBe('database');
    expect(state.preview).toBeNull();
    expect(state.isReading).toBe(false);

    await state.read(path);
    expect(state.error).toBeNull();
    expect(state.preview).toEqual(preview);
  });

  it('adds the records once', async () => {
    const state = await previewed();
    const importing = state.import('merge');
    expect(state.isImporting).toBe(true);
    await state.import('merge');
    await importing;
    expect(commands.executeImport).toHaveBeenCalledExactlyOnceWith({
      sessionId: 's1',
      mode: 'merge'
    });
    expect(state.result).toEqual(result);
    expect(state.isImporting).toBe(false);
  });

  it('imports nothing before an archive is read', async () => {
    await new ImportState().import('merge');
    expect(commands.executeImport).not.toHaveBeenCalled();
  });

  it('starts over, with the reason, when the import fails', async () => {
    commands.executeImport.mockRejectedValue(failure);
    const state = await previewed();
    await state.import('merge');
    expect(state.error?.kind).toBe('database');
    expect(state.preview).toBeNull();
    expect(state.result).toBeNull();
  });

  it.each(['analyzeImportPackage', 'getImportPreview', 'executeImport'] as const)(
    'logs the text and the id of the error when %s fails',
    async (command) => {
      commands[command].mockRejectedValue(failure);
      const state = new ImportState();
      await state.read(path);
      await state.import('merge');
      expect(log.error).toHaveBeenCalledExactlyOnceWith(expect.stringMatching(/: locked \(e-1\)$/));
    }
  );

  it('ends the session when the preview is cancelled, also when that fails', async () => {
    commands.cancelImportSession.mockRejectedValue(failure);
    const state = await previewed();
    await state.cancel();
    expect(ended()).toEqual(['s1']);
    expect(state.preview).toBeNull();
    expect(state.error).toBeNull();
  });

  it('has no session left to end after an import', async () => {
    const state = await previewed();
    await state.import('merge');
    await state.cancel();
    expect(state.result).toBeNull();
    expect(ended()).toEqual([]);
  });

  it('ends a session that starts after it was cancelled, and shows nothing of it', async () => {
    const analysis = Promise.withResolvers<unknown>();
    commands.analyzeImportPackage.mockReturnValue(analysis.promise);
    const state = new ImportState();
    const reading = state.read(path);
    await state.cancel();
    expect(state.isReading).toBe(false);
    analysis.resolve({ sessionId: 'late' });
    await reading;
    expect(ended()).toEqual(['late']);
    expect(commands.getImportPreview).not.toHaveBeenCalled();
    expect(state.preview).toBeNull();
  });

  it('shows the archive that was read last, whichever answers first', async () => {
    const older = Promise.withResolvers<unknown>();
    commands.getImportPreview.mockReturnValueOnce(older.promise);
    const state = new ImportState();
    const first = state.read('/old.zip');
    await vi.waitFor(() => expect(commands.getImportPreview).toHaveBeenCalledOnce());
    await state.read(path);
    older.resolve({ sessionId: 'old', canImport: false });
    await first;
    expect(state.preview).toEqual(preview);
  });

  it('cannot be cancelled while the records are added', async () => {
    const running = Promise.withResolvers<unknown>();
    commands.executeImport.mockReturnValue(running.promise);
    const state = await previewed();
    const importing = state.import('merge');
    await state.cancel();
    expect(ended()).toEqual([]);
    running.resolve(result);
    await importing;
    expect(state.result).toEqual(result);
  });
});
