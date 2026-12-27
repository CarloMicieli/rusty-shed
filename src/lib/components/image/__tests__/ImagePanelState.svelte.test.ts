import { beforeEach, describe, expect, it, vi } from 'vitest';

const native = vi.hoisted(() => ({ readFile: vi.fn(), onDragDropEvent: vi.fn(), stop: vi.fn() }));
vi.mock('@tauri-apps/plugin-fs', () => ({ readFile: native.readFile }));
vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({ onDragDropEvent: native.onDragDropEvent })
}));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { error: vi.fn() } }));

import { ImagePanelState } from '../ImagePanelState.svelte';

const bytes = new Uint8Array([1, 2, 3]);
let revoke: ReturnType<typeof vi.spyOn>;

describe('ImagePanelState', () => {
  beforeEach(() => {
    let next = 0;
    vi.spyOn(URL, 'createObjectURL').mockImplementation(() => `blob:${next++}`);
    revoke = vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
    revoke.mockClear();
    native.readFile.mockReset().mockResolvedValue(bytes);
    native.stop.mockReset();
    native.onDragDropEvent.mockReset().mockResolvedValue(native.stop);
  });

  describe('showing an image', () => {
    it('keeps the old version until the new one is read, then releases it', async () => {
      const state = new ImagePanelState();
      await state.show('/a.jpg');
      expect(state.url).toBe('blob:0');

      const again = state.show('/a.jpg');
      expect(state.url).toBe('blob:0');
      await again;
      expect(state.url).toBe('blob:1');
      expect(revoke).toHaveBeenCalledExactlyOnceWith('blob:0');
    });

    it('never shows the image of something else', async () => {
      const state = new ImagePanelState();
      await state.show('/a.jpg');
      native.readFile.mockRejectedValue(new Error('missing file'));
      const other = state.show('/b.jpg');
      expect(state.url).toBeNull();
      await other;
      expect(state.url).toBeNull();
    });

    it('shows the image that was asked for last, whichever is read first', async () => {
      const slow = Promise.withResolvers<Uint8Array>();
      native.readFile.mockReturnValueOnce(slow.promise);
      const state = new ImagePanelState();
      const first = state.show('/slow.jpg');
      await state.show('/fast.jpg');
      slow.resolve(bytes);
      await first;
      expect(state.url).toBe('blob:0');
      expect(URL.createObjectURL).toHaveBeenCalledOnce();
    });

    it('leaves nothing behind when the panel goes away', async () => {
      const slow = Promise.withResolvers<Uint8Array>();
      const state = new ImagePanelState();
      await state.show('/a.jpg');
      native.readFile.mockReturnValueOnce(slow.promise);
      const late = state.show('/a.jpg');
      state.destroy();
      slow.resolve(bytes);
      await late;
      expect(state.url).toBeNull();
      expect(revoke).toHaveBeenCalledExactlyOnceWith('blob:0');
    });
  });

  describe('dropped files', () => {
    function follow(isTarget = true) {
      const state = new ImagePanelState();
      const handlers = { isTarget: () => isTarget, onDropped: vi.fn(), onRefused: vi.fn() };
      const stop = state.followDrags(handlers);
      const listener = native.onDragDropEvent.mock.calls[0][0];
      const send = (type: string, ...paths: string[]) => listener({ payload: { type, paths } });
      return { state, stop, send, ...handlers };
    }

    it('takes an image, with its name and type', async () => {
      const { state, send, onDropped } = follow();
      send('enter', 'C:\\photos\\E 656.PNG');
      expect(state.isDraggedOver).toBe(true);
      send('over');
      expect(state.isDraggedOver).toBe(true);
      send('drop', 'C:\\photos\\E 656.PNG');
      expect(state.isDraggedOver).toBe(false);
      await vi.waitFor(() => expect(onDropped).toHaveBeenCalledOnce());
      expect(onDropped.mock.calls[0][0]).toMatchObject({ name: 'E 656.PNG', type: 'image/png' });
    });

    it('refuses what is not an image without reading it', () => {
      const { send, onDropped, onRefused } = follow();
      send('drop', '/manual.pdf');
      expect(onRefused).toHaveBeenCalledExactlyOnceWith('format');
      expect(native.readFile).not.toHaveBeenCalled();
      expect(onDropped).not.toHaveBeenCalled();
    });

    it('refuses an image that is too large, as the web page does', async () => {
      native.readFile.mockResolvedValue(new Uint8Array(50 * 1024 * 1024 + 1));
      const { send, onDropped, onRefused } = follow();
      send('drop', '/huge.jpg');
      await vi.waitFor(() => expect(onRefused).toHaveBeenCalledExactlyOnceWith('size'));
      expect(onDropped).not.toHaveBeenCalled();
    });

    it('tells when the file cannot be read', async () => {
      native.readFile.mockRejectedValue(new Error('forbidden path'));
      const { send, onRefused } = follow();
      send('drop', '/a.jpg');
      await vi.waitFor(() => expect(onRefused).toHaveBeenCalledExactlyOnceWith('unreadable'));
    });

    it('ignores what is not for the panel, or comes after it is gone', async () => {
      const covered = follow(false);
      covered.send('enter', '/a.jpg');
      expect(covered.state.isDraggedOver).toBe(false);
      covered.send('drop', '/a.jpg');

      native.onDragDropEvent.mockClear();
      const gone = follow();
      gone.stop();
      gone.send('drop', '/a.jpg');
      expect(native.readFile).not.toHaveBeenCalled();
      await vi.waitFor(() => expect(native.stop).toHaveBeenCalledOnce());
    });
  });
});
