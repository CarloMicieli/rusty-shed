import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const native = vi.hoisted(() => ({ open: vi.fn(), readFile: vi.fn(), previewImage: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands: { previewImage: native.previewImage } }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: native.open }));
vi.mock('@tauri-apps/plugin-fs', () => ({ readFile: native.readFile }));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: () => Promise.resolve('/home') }));
vi.mock('@tauri-apps/api/core', () => ({ convertFileSrc: (path: string) => `asset:${path}` }));
vi.mock('@tauri-apps/api/webviewWindow', () => ({ getCurrentWebviewWindow: vi.fn() }));

import { chooseImage } from '#lib/services/images.ts';

const GALLERY = 'content://media/picker_get_content/0/media/35';
const text = (value: string) => [...value].map((char) => char.charCodeAt(0));
/** The start of a file of the family of the MPEG-4: its brands say what it is */
const ftyp = (brand: string, ...compatible: string[]) => [
  ...[0, 0, 0, 16 + compatible.length * 4],
  ...text(`ftyp${brand}`),
  ...[0, 0, 0, 0],
  ...text(compatible.join(''))
];
const JPEG = [0xff, 0xd8, 0xff, 0xe1];
const PNG = [0x89, ...text('PNG')];

function choose(path: string | null, content: number[] = JPEG) {
  native.open.mockResolvedValue(path);
  native.readFile.mockResolvedValue(new Uint8Array(content));
  return chooseImage('Images');
}

describe('chooseImage', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    native.previewImage.mockResolvedValue(null);
    vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:photo');
  });

  it('shows a photo of the Android gallery, which has an address instead of a path', async () => {
    const chosen = await choose(GALLERY);

    expect(chosen).toMatchObject({ ok: true, data: { src: 'blob:photo', fileName: 'photo.jpg' } });
    expect(native.open).toHaveBeenCalledWith(expect.objectContaining({ pickerMode: 'image' }));
    expect(native.readFile).toHaveBeenCalledExactlyOnceWith(GALLERY);
  });

  it('keeps the file as it is for the original', async () => {
    const chosen = await choose(GALLERY);

    const original = chosen.ok && (await chosen.data?.readOriginal());
    expect(original).toMatchObject({ ok: true, data: { type: 'image/jpeg', size: JPEG.length } });
  });

  it.each([
    ['PNG', PNG, 'photo.png'],
    ['WebP', [...text('RIFF'), 0, 0, 0, 0, ...text('WEBP')], 'photo.webp'],
    ['AVIF', ftyp('avif', 'mif1'), 'photo.avif'],
    ['AVIF with a general brand', ftyp('mif1', 'avif', 'miaf'), 'photo.avif']
  ])('recognises a %s by its content', async (_, content, fileName) => {
    expect(await choose(GALLERY, content)).toMatchObject({ ok: true, data: { fileName } });
  });

  it('keeps the name of a file, unless its extension is wrong', async () => {
    expect(await choose('/photos/E 656.JPG')).toMatchObject({ data: { fileName: 'E 656.JPG' } });
    expect(await choose('/photos/E 656.jpg', PNG)).toMatchObject({
      data: { fileName: 'E 656.png' }
    });
  });

  it('shows a preview of an AVIF where the web view needs it', async () => {
    native.previewImage.mockResolvedValue('/previews/1.png');
    expect(await choose('/photos/a.avif', ftyp('avif'))).toMatchObject({
      data: { src: 'asset:/previews/1.png' }
    });
  });

  it.each([
    ['a HEIC photo', ftyp('heic', 'mif1'), () => m.upload_error_heic()],
    ['another format', text('GIF89a'), () => m.upload_error_unsupported_format()]
  ])('says that %s is not supported, instead of damaged', async (_, content, message) => {
    expect(await choose(GALLERY, content)).toMatchObject({
      ok: false,
      error: { kind: 'business_rule', message: message() }
    });
  });

  it('refuses a file that is too large', async () => {
    native.open.mockResolvedValue(GALLERY);
    native.readFile.mockResolvedValue({ byteLength: 51 * 1024 * 1024 });
    expect(await chooseImage('Images')).toMatchObject({
      ok: false,
      error: { message: m.error_image_too_large({ maxSize: 50 }) }
    });
  });

  it('returns nothing when the user cancels', async () => {
    expect(await choose(null)).toEqual({ ok: true, data: null });
    expect(native.readFile).not.toHaveBeenCalled();
  });
});
