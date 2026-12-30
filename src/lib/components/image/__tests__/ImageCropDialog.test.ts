import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({ encodeAvif: vi.fn() }));
const toBlob = vi.hoisted(() => vi.fn());
const toCanvas = vi.hoisted(() => vi.fn());
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { error: vi.fn() } }));

// cropperjs v2 uses Web Components, which are not available here
vi.mock('cropperjs', () => {
  const selection = {
    $center: vi.fn(),
    $toCanvas: toCanvas
  };
  const image = { $ready: () => Promise.resolve(), $center: vi.fn() };
  return {
    default: class {
      getCropperCanvas = () => null;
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
    toBlob.mockImplementation((done: BlobCallback) => done(new Blob([new Uint8Array([1, 2, 3])])));
    toCanvas.mockResolvedValue({ toBlob });
    onSave.mockResolvedValue({ ok: true, data: null });
  });

  it('saves the crop as a JPEG', async () => {
    await fireEvent.click(await renderDialog());
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(onSave).toHaveBeenCalledExactlyOnceWith('photo.jpg', [1, 2, 3]);
    expect(toBlob).toHaveBeenCalledWith(expect.anything(), 'image/jpeg', 0.9);
    expect(toCanvas.mock.calls[0][0].beforeDraw).toBeTypeOf('function');
    expect(commands.encodeAvif).not.toHaveBeenCalled();
    expect(onCancel).not.toHaveBeenCalled();
  });

  it('saves the crop of an AVIF as an AVIF, without a background', async () => {
    commands.encodeAvif.mockResolvedValue([9, 9]);
    await fireEvent.click(await renderDialog('photo.AVIF'));
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(toBlob).toHaveBeenCalledWith(expect.anything(), 'image/png', 0.9);
    expect(toCanvas.mock.calls[0][0].beforeDraw).toBeUndefined();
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
    expect(toCanvas).not.toHaveBeenCalled();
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
});
