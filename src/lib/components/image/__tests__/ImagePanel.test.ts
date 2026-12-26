import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import { listen } from '@tauri-apps/api/event';
import ImagePanel from '../ImagePanel.svelte';

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {}))
}));

vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn(() => Promise.resolve(new Uint8Array([1, 2, 3])))
}));

vi.mock('#lib/toaster.ts', () => ({
  toaster: {
    error: vi.fn(),
    dismiss: vi.fn(),
    success: vi.fn(),
    loading: vi.fn()
  }
}));

describe('ImagePanel', () => {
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
    vi.mocked(listen).mockClear();
    render(ImagePanel, {
      props: { imagePath: null, alt: 'Roco 1234', editable: true, onImageDropped }
    });
    const drop = vi.mocked(listen).mock.calls.find(([name]) => name === 'tauri://drag-drop')![1];
    const event = { event: 'tauri://drag-drop', id: 1, payload: { paths: ['/a/photo.png'] } };
    const onTop = vi.spyOn(document, 'elementFromPoint');

    onTop.mockReturnValue(document.body);
    await drop(event as never);
    expect(onImageDropped).not.toHaveBeenCalled();

    onTop.mockReturnValue(document.querySelector('[role="img"]'));
    await drop(event as never);
    expect(onImageDropped).toHaveBeenCalledOnce();
    expect(onImageDropped.mock.calls[0][0].name).toBe('photo.png');
    onTop.mockRestore();
  });
});
