import { beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest';

const commands = vi.hoisted(() => ({
  getImage: vi.fn(),
  getRailwayModelImage: vi.fn(),
  previewImage: vi.fn()
}));
const readFile = vi.hoisted(() => vi.fn());
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('@tauri-apps/plugin-fs', () => ({ readFile }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { error: vi.fn() } }));

import { clearCachedImage } from '#lib/state/image-cache.ts';
import { loadModelImage, loadTrackImage } from '#lib/state/images.ts';

let createObjectURL: MockInstance<typeof URL.createObjectURL>;

let id: string;
let nextId = 0;

describe('loading an image', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // The cache outlives the tests, as it does the pages
    id = `model-${nextId++}`;
    let nextUrl = 0;
    createObjectURL = vi
      .spyOn(URL, 'createObjectURL')
      .mockImplementation(() => `blob:${id}-${nextUrl++}`);
    commands.getRailwayModelImage.mockResolvedValue('/images/photo.PNG');
    readFile.mockResolvedValue(new Uint8Array([1, 2, 3]));
  });

  it('reads the file once and keeps its type', async () => {
    const url = await loadModelImage(id);

    expect(url).toBe(`blob:${id}-0`);
    expect(await loadModelImage(id)).toBe(url);
    expect(readFile).toHaveBeenCalledExactlyOnceWith('/images/photo.PNG');
    expect((createObjectURL.mock.calls[0][0] as Blob).type).toBe('image/png');
  });

  it('reads the preview of an AVIF', async () => {
    commands.getRailwayModelImage.mockResolvedValue('/images/photo.avif');
    commands.previewImage.mockResolvedValue('/previews/1.png');
    expect(await loadModelImage(id)).toBe(`blob:${id}-0`);
    expect(commands.previewImage).toHaveBeenCalledExactlyOnceWith({
      kind: 'path',
      value: '/images/photo.avif'
    });
    expect(readFile).toHaveBeenCalledExactlyOnceWith('/previews/1.png');
    expect((createObjectURL.mock.calls[0][0] as Blob).type).toBe('image/png');
  });

  it('reads the AVIF itself where the web view can show it', async () => {
    commands.getRailwayModelImage.mockResolvedValue('/images/photo.avif');
    commands.previewImage.mockResolvedValue(null);
    await loadModelImage(id);
    expect(readFile).toHaveBeenCalledExactlyOnceWith('/images/photo.avif');
    expect((createObjectURL.mock.calls[0][0] as Blob).type).toBe('image/avif');
  });

  it('asks for the kind of image it shows', async () => {
    commands.getImage.mockResolvedValue('/images/track.png');
    await loadTrackImage(id);
    expect(commands.getRailwayModelImage).not.toHaveBeenCalled();
    expect(commands.getImage).toHaveBeenCalledExactlyOnceWith({ kind: 'track', id });
  });

  it('shares one URL between two places that show the same photo', async () => {
    const [first, second] = await Promise.all([loadModelImage(id), loadModelImage(id)]);
    expect(second).toBe(first);
    expect(createObjectURL).toHaveBeenCalledOnce();
  });

  it('returns nothing without a photo, or when it cannot be read, and tries again later', async () => {
    commands.getRailwayModelImage.mockResolvedValueOnce(null);
    expect(await loadModelImage(id)).toBeNull();
    readFile.mockRejectedValueOnce(new Error('missing file'));
    expect(await loadModelImage(id)).toBeNull();

    expect(await loadModelImage(id)).toBe(`blob:${id}-0`);
  });

  it('does not bring back a photo that was replaced while it was being read', async () => {
    let finishReading!: (bytes: Uint8Array) => void;
    readFile.mockReturnValueOnce(new Promise((resolve) => (finishReading = resolve)));
    const old = loadModelImage(id);
    await vi.waitFor(() => expect(readFile).toHaveBeenCalledOnce());

    clearCachedImage(id);
    finishReading(new Uint8Array([1]));
    const oldUrl = await old;

    expect(await loadModelImage(id)).not.toBe(oldUrl);
    expect(readFile).toHaveBeenCalledTimes(2);
  });
});
