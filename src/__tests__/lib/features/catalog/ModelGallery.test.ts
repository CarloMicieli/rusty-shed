import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getRailwayModelImages: vi.fn(),
  setPreferredRailwayModelImage: vi.fn(),
  deleteRailwayModelImage: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn().mockResolvedValue(new Uint8Array([1]))
}));
vi.mock('#lib/services/files.ts', () => ({ onFileDrag: () => () => {}, chooseFile: vi.fn() }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { error: vi.fn() } }));

import ModelGallery from '#lib/features/catalog/components/ModelGallery.svelte';

const image = (id: string, isPreferred = false) => ({ id, path: `/${id}.png`, isPreferred });
const thumbnail = (number: number) =>
  screen.findByRole('button', { name: new RegExp(`Show image ${number} of`) });

describe('ModelGallery', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.getRailwayModelImages.mockResolvedValue([image('a'), image('b', true)]);
    commands.setPreferredRailwayModelImage.mockResolvedValue(null);
    commands.deleteRailwayModelImage.mockResolvedValue(null);
  });

  const show = (editable = true) =>
    render(ModelGallery, { props: { modelId: 'm', alt: 'ACME 1', editable } });

  it('marks the image on screen and the preferred one apart', async () => {
    show();
    expect(await thumbnail(2)).toHaveAttribute('aria-current', 'true');
    expect(await thumbnail(2)).toHaveTextContent('Preferred image');

    await fireEvent.click(await thumbnail(1));
    expect(await thumbnail(1)).toHaveAttribute('aria-current', 'true');
    expect(await thumbnail(2)).not.toHaveAttribute('aria-current');
    expect(await thumbnail(2)).toHaveTextContent('Preferred image');
    expect(commands.setPreferredRailwayModelImage).not.toHaveBeenCalled();
  });

  it('prefers the image on screen on request', async () => {
    show();
    await fireEvent.click(await thumbnail(1));
    commands.getRailwayModelImages.mockResolvedValue([image('a', true), image('b')]);
    await fireEvent.click(await screen.findByRole('button', { name: 'Use as preferred image' }));
    await waitFor(async () => expect(await thumbnail(1)).toHaveTextContent('Preferred image'));
    expect(commands.setPreferredRailwayModelImage).toHaveBeenCalledExactlyOnceWith({
      modelId: 'm',
      imageId: 'a'
    });
    expect(screen.getByRole('button', { name: 'Preferred image' })).toBeDisabled();
  });

  it('asks before deleting the image on screen', async () => {
    show();
    await fireEvent.click(await screen.findByRole('button', { name: 'Delete image' }));
    expect(commands.deleteRailwayModelImage).not.toHaveBeenCalled();
    const dialog = await screen.findByRole('alertdialog');
    const confirm = [...dialog.querySelectorAll('button')].find(
      (button) => button.textContent?.trim() === 'Delete image'
    );
    await fireEvent.click(confirm!);
    await waitFor(() =>
      expect(commands.deleteRailwayModelImage).toHaveBeenCalledExactlyOnceWith({
        modelId: 'm',
        imageId: 'b'
      })
    );
  });

  it('shows no strip for a single image', async () => {
    commands.getRailwayModelImages.mockResolvedValue([image('a', true)]);
    show();
    expect(await screen.findByRole('button', { name: 'Add image' })).toBeInTheDocument();
    expect(screen.queryByRole('list')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Preferred image' })).toBeNull();
  });

  it('offers to add the first image', async () => {
    commands.getRailwayModelImages.mockResolvedValue([]);
    show();
    expect(await screen.findByRole('button', { name: 'Upload image' })).toBeInTheDocument();
  });

  it('only browses when it is not editable', async () => {
    show(false);
    await thumbnail(1);
    for (const name of ['Add image', 'Delete image', 'Preferred image']) {
      expect(screen.queryByRole('button', { name })).toBeNull();
    }
  });
});
