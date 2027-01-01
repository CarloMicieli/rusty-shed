import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({ encodeAvif: vi.fn() }));
const toBlob = vi.hoisted(() => vi.fn());
const selection = vi.hoisted(() => ({
  aspectRatio: NaN,
  x: 0,
  y: 0,
  width: 700,
  height: 300,
  $center: vi.fn(),
  $change: vi.fn(),
  $toCanvas: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { error: vi.fn() } }));

// cropperjs v2 uses Web Components, which are not available here
vi.mock('cropperjs', () => {
  const box = (x: number, y: number, width: number, height: number) => ({
    style: {},
    getBoundingClientRect: () => ({ x, y, width, height })
  });
  // A picture of 400 x 300 in the middle of an area of 700 x 300
  const canvas = box(20, 10, 700, 300);
  const image = { ...box(170, 10, 400, 300), $ready: () => Promise.resolve(), $center: vi.fn() };
  return {
    default: class {
      getCropperCanvas = () => canvas;
      getCropperSelection = () => selection;
      getCropperImage = () => image;
      destroy = () => {};
    }
  };
});

import ImageCropDialog from '../ImageCropDialog.svelte';

const readOriginal = vi.fn();
const onSave = vi.fn();
const onSaved = vi.fn();
const onCancel = vi.fn();

async function renderDialog(fileName = 'photo.png') {
  render(ImageCropDialog, {
    props: {
      imageSrc: 'blob:http://localhost/photo',
      fileName,
      readOriginal,
      label: 'trn:track:roco:42410',
      onSave,
      onSaved,
      onCancel
    }
  });
  const confirm = await screen.findByRole('button', { name: 'Apply crop' });
  await waitFor(() => expect(confirm).toBeEnabled());
  return confirm;
}

describe('ImageCropDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    selection.aspectRatio = NaN;
    toBlob.mockImplementation((done: BlobCallback) => done(new Blob([new Uint8Array([1, 2, 3])])));
    selection.$toCanvas.mockResolvedValue({ toBlob });
    onSave.mockResolvedValue({ ok: true, data: null });
  });

  it('saves the crop as a JPEG', async () => {
    await fireEvent.click(await renderDialog());
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(onSave).toHaveBeenCalledExactlyOnceWith('photo.jpg', [1, 2, 3]);
    expect(toBlob).toHaveBeenCalledWith(expect.anything(), 'image/jpeg', 0.9);
    expect(selection.$toCanvas.mock.calls[0][0].beforeDraw).toBeTypeOf('function');
    expect(commands.encodeAvif).not.toHaveBeenCalled();
    expect(onCancel).not.toHaveBeenCalled();
  });

  it('saves the crop of an AVIF as an AVIF, without a background', async () => {
    commands.encodeAvif.mockResolvedValue([9, 9]);
    await fireEvent.click(await renderDialog('photo.AVIF'));
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(toBlob).toHaveBeenCalledWith(expect.anything(), 'image/png', 0.9);
    expect(selection.$toCanvas.mock.calls[0][0].beforeDraw).toBeUndefined();
    expect(commands.encodeAvif).toHaveBeenCalledExactlyOnceWith({ fileData: [1, 2, 3] });
    expect(onSave).toHaveBeenCalledExactlyOnceWith('photo.avif', [9, 9]);
  });

  it('stays open when the crop cannot be converted', async () => {
    commands.encodeAvif.mockRejectedValue(new Error('no encoder'));
    await fireEvent.click(await renderDialog('photo.avif'));
    expect(await screen.findByText(/error/i)).toBeInTheDocument();
    expect(onSave).not.toHaveBeenCalled();
    expect(onSaved).not.toHaveBeenCalled();
  });

  it('stores the original file as it is', async () => {
    readOriginal.mockResolvedValue({ ok: true, data: new Blob([new Uint8Array([4, 5])]) });
    await renderDialog();
    await fireEvent.click(screen.getByRole('button', { name: 'Use original' }));
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(onSave).toHaveBeenCalledExactlyOnceWith('photo.png', [4, 5]);
    expect(selection.$toCanvas).not.toHaveBeenCalled();
  });

  it('refuses an original that is too large', async () => {
    const data = new Blob(['x']);
    Object.defineProperty(data, 'size', { value: 51 * 1024 * 1024 });
    readOriginal.mockResolvedValue({ ok: true, data });
    await renderDialog();
    await fireEvent.click(screen.getByRole('button', { name: 'Use original' }));
    expect(await screen.findByText(/Maximum size is 50 MB/)).toBeInTheDocument();
    expect(onSave).not.toHaveBeenCalled();
  });

  it('stays open and tells why the image was not saved', async () => {
    onSave.mockResolvedValue({
      ok: false,
      error: { kind: 'business_rule', message: 'Disk is full' }
    });
    await fireEvent.click(await renderDialog());
    expect(await screen.findByText(/Disk is full/)).toBeInTheDocument();
    expect(onSaved).not.toHaveBeenCalled();
  });

  it('cancels without saving', async () => {
    await renderDialog();
    await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onCancel).toHaveBeenCalledOnce();
    expect(onSave).not.toHaveBeenCalled();
  });

  it('reshapes the frame as soon as a ratio is chosen', async () => {
    await renderDialog();
    const option = (name: string) => screen.getByRole('button', { name });
    expect(option('Free')).toHaveAttribute('aria-pressed', 'true');

    await fireEvent.click(option('16:9'));
    expect(selection.aspectRatio).toBeCloseTo(16 / 9);
    expect(selection.$change).toHaveBeenLastCalledWith(150, 37.5, 400, 225);
    expect(option('16:9')).toHaveAttribute('aria-pressed', 'true');
    expect(option('Free')).toHaveAttribute('aria-pressed', 'false');

    await fireEvent.click(option('Train/Wide (3:1)'));
    expect(selection.aspectRatio).toBe(3);
    const [x, y, width, height] = selection.$change.mock.lastCall ?? [];
    expect([x, y, width]).toEqual([150, expect.closeTo(83.33), 400]);
    expect(height).toBeCloseTo(133.33);
    expect(screen.getByText(/Fixed 3:1 format/)).toBeInTheDocument();
  });

  it('leaves the frame where it is when it becomes free', async () => {
    await renderDialog();
    await fireEvent.click(screen.getByRole('button', { name: '16:9' }));
    selection.$change.mockClear();
    await fireEvent.click(screen.getByRole('button', { name: 'Free' }));
    expect(selection.aspectRatio).toBeNaN();
    expect(selection.$change).not.toHaveBeenCalled();
  });
});
