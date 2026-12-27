import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import ImagePanel from '../ImagePanel.svelte';

const onDragDropEvent = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({ onDragDropEvent })
}));

vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn(() => Promise.resolve(new Uint8Array([1, 2, 3])))
}));

describe('ImagePanel', () => {
  beforeEach(() => {
    onDragDropEvent.mockReset().mockResolvedValue(() => {});
  });

  it('calls onError for non-image file drops', async () => {
    const onError = vi.fn();

    const { container } = render(ImagePanel, {
      props: {
        imagePath: null,
        alt: 'Roco 1234',
        editable: true,
        onError
      }
    });

    const panel = container.querySelector('[role="img"]') as HTMLElement;
    const file = new File(['pdf'], 'spec.pdf', { type: 'application/pdf' });

    await fireEvent.drop(panel, {
      dataTransfer: { files: [file] }
    });

    expect(onError).toHaveBeenCalledWith(expect.stringContaining('Unsupported image format'));
  });

  it('calls onError when dropped image exceeds 50MB', async () => {
    const onError = vi.fn();

    const { container } = render(ImagePanel, {
      props: {
        imagePath: null,
        alt: 'Roco 1234',
        editable: true,
        onError
      }
    });

    const panel = container.querySelector('[role="img"]') as HTMLElement;
    const file = new File(['big'], 'huge.png', { type: 'image/png' });
    Object.defineProperty(file, 'size', { value: 51 * 1024 * 1024 });

    await fireEvent.drop(panel, {
      dataTransfer: { files: [file] }
    });

    expect(onError).toHaveBeenCalledWith('Image file is too large. Maximum size is 50 MB.');
  });

  it('calls onImageDropped for valid image files', async () => {
    const onImageDropped = vi.fn();

    const { container } = render(ImagePanel, {
      props: {
        imagePath: null,
        alt: 'Roco 1234',
        editable: true,
        onImageDropped
      }
    });

    const panel = container.querySelector('[role="img"]') as HTMLElement;
    const file = new File(['png'], 'ok.png', { type: 'image/png' });

    await fireEvent.drop(panel, {
      dataTransfer: { files: [file] }
    });

    expect(onImageDropped).toHaveBeenCalledOnce();
    expect(onImageDropped.mock.calls[0][0]).toBe(file);
  });

  it('ignores files dropped on what covers it', async () => {
    const onImageDropped = vi.fn();
    render(ImagePanel, {
      props: { imagePath: null, alt: 'Roco 1234', editable: true, onImageDropped }
    });
    const send = onDragDropEvent.mock.calls[0][0];
    const event = { payload: { type: 'drop', paths: ['/a/photo.png'] } };
    const onTop = vi.spyOn(document, 'elementFromPoint');

    onTop.mockReturnValue(document.body);
    send(event);
    await Promise.resolve();
    expect(onImageDropped).not.toHaveBeenCalled();

    onTop.mockReturnValue(document.querySelector('[role="img"]'));
    send(event);
    await vi.waitFor(() => expect(onImageDropped).toHaveBeenCalledOnce());
    expect(onImageDropped.mock.calls[0][0].name).toBe('photo.png');
    onTop.mockRestore();
  });
});
