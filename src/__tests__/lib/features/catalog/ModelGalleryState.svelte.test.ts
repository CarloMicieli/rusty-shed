import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getRailwayModelImages: vi.fn(),
  addRailwayModelImage: vi.fn(),
  setPreferredRailwayModelImage: vi.fn(),
  deleteRailwayModelImage: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { error: vi.fn() } }));

import { ModelGalleryState } from '#lib/features/catalog/ModelGalleryState.svelte.ts';
import { imageVersion } from '#lib/state/image-cache.ts';

const image = (id: string, isPreferred = false) => ({ id, path: `/${id}.png`, isPreferred });

describe('ModelGalleryState', () => {
  let gallery: ModelGalleryState;

  beforeEach(async () => {
    vi.resetAllMocks();
    commands.getRailwayModelImages.mockResolvedValue([image('a'), image('b', true), image('c')]);
    gallery = new ModelGalleryState();
    await gallery.load('m');
  });

  it('starts from the preferred image, and browsing changes nothing', () => {
    expect(gallery.current?.id).toBe('b');
    gallery.select('c');
    expect(gallery.current?.id).toBe('c');
    expect(commands.setPreferredRailwayModelImage).not.toHaveBeenCalled();
  });

  it('shows an image once it is added, and tells the thumbnails', async () => {
    const version = imageVersion('m');
    commands.addRailwayModelImage.mockResolvedValue('d');
    commands.getRailwayModelImages.mockResolvedValue([image('b', true), image('d')]);
    expect(await gallery.add('d.png', [1])).toMatchObject({ ok: true });
    expect(gallery.current?.id).toBe('d');
    expect(imageVersion('m')).toBeGreaterThan(version);
  });

  it('goes back to the preferred image after deleting the one on screen', async () => {
    gallery.select('c');
    commands.getRailwayModelImages.mockResolvedValue([image('a'), image('b', true)]);
    await gallery.removeCurrent();
    expect(commands.deleteRailwayModelImage).toHaveBeenCalledExactlyOnceWith({
      modelId: 'm',
      imageId: 'c'
    });
    expect(gallery.current?.id).toBe('b');
  });

  it('prefers the image on screen, and keeps showing it', async () => {
    gallery.select('c');
    commands.getRailwayModelImages.mockResolvedValue([image('a'), image('c', true)]);
    await gallery.preferCurrent();
    expect(commands.setPreferredRailwayModelImage).toHaveBeenCalledExactlyOnceWith({
      modelId: 'm',
      imageId: 'c'
    });
    expect(gallery.current).toEqual(image('c', true));
  });

  it('keeps everything as it was when a change fails', async () => {
    gallery.select('c');
    commands.deleteRailwayModelImage.mockRejectedValue(new Error('locked'));
    expect(await gallery.removeCurrent()).toMatchObject({ ok: false });
    expect(gallery.current?.id).toBe('c');
    expect(gallery.images).toHaveLength(3);
  });

  it('ignores the images of a model that is no longer on screen', async () => {
    let answer!: (images: unknown[]) => void;
    commands.getRailwayModelImages.mockReturnValueOnce(new Promise((r) => (answer = r)));
    const late = gallery.load('m');
    commands.getRailwayModelImages.mockResolvedValue([]);
    await gallery.load('other');
    answer([image('a')]);
    await late;
    expect(gallery.images).toEqual([]);
    expect(gallery.current).toBeNull();
  });
});
