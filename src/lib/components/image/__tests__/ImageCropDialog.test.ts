import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

// cropperjs v2 uses Web Components, which are not available here
vi.mock('cropperjs', () => {
  const selection = {
    $center: vi.fn(),
    $toCanvas: () =>
      Promise.resolve({
        toBlob: (done: BlobCallback) =>
          done(new Blob([new Uint8Array([1, 2, 3])], { type: 'image/jpeg' }))
      })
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

const onSave = vi.fn();
const onSaved = vi.fn();
const onCancel = vi.fn();

async function renderDialog() {
  render(ImageCropDialog, {
    props: {
      imageSrc: 'blob:http://localhost/photo',
      fileName: 'photo.png',
      label: 'trn:track:roco:42410',
      onSave,
      onSaved,
      onCancel
    }
  });
  const confirm = await screen.findByRole('button', { name: 'Apply Crop' });
  await waitFor(() => expect(confirm).toBeEnabled());
  return confirm;
}

describe('ImageCropDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    onSave.mockResolvedValue({ ok: true, data: null });
  });

  it('saves the crop as a JPEG', async () => {
    await fireEvent.click(await renderDialog());
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(onSave).toHaveBeenCalledExactlyOnceWith('photo.jpg', [1, 2, 3]);
    expect(onCancel).not.toHaveBeenCalled();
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
