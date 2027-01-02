import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
const clearCachedImage = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('#lib/state/image-cache.ts', async (original) => ({
  ...(await original<typeof import('#lib/state/image-cache.ts')>()),
  clearCachedImage
}));

import { PublicationsState } from '#lib/features/publications/index.ts';
import { makeBook, owned } from './fixtures';

const steam = makeBook('Steam', owned());
const args = {
  language: 'en',
  pages: null,
  coverPrice: null,
  descriptions: { en: null, it: null, de: null, fr: null },
  details: {
    type: 'BOOK' as const,
    title: 'Diesel',
    authors: ['First'],
    publisher: 'Ian Allan',
    isbn: null,
    edition: null,
    publicationYear: null
  }
};
const refusal = { DatabaseError: { message: 'Disk full', error_id: 'e-1' } };

/** What each command answers; a function may also fail or wait */
let answers: Record<string, () => unknown>;
const called = () => invoke.mock.calls.map(([command]) => command as string);

describe('PublicationsState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    answers = { get_publications: () => [steam], get_magazine_series: () => [] };
    invoke.mockImplementation(async (command: string) => answers[command]?.() ?? null);
  });

  it('has no publications until they are loaded', async () => {
    const state = new PublicationsState();
    expect(state.publications).toBeNull();
    const loading = state.load();
    expect(state.isLoading).toBe(true);
    await loading;
    expect(state.isLoading).toBe(false);
    expect(state.publications).toEqual([steam]);
  });

  it('keeps the publications when a later load fails, until one succeeds', async () => {
    const state = new PublicationsState();
    await state.load();
    answers.get_magazine_series = () => Promise.reject(refusal);
    await state.load();
    expect(state.error?.kind).toBe('database');
    expect(state.publications).toEqual([steam]);

    answers.get_magazine_series = () => [];
    await state.load();
    expect(state.error).toBeNull();
  });

  it('ignores an older load, whose caller waits for the newer one', async () => {
    let answerOld = (_views: unknown) => {};
    let answerNew = (_views: unknown) => {};
    const state = new PublicationsState();
    answers.get_publications = () => new Promise((resolve) => (answerOld = resolve));
    const older = state.load();
    answers.get_publications = () => new Promise((resolve) => (answerNew = resolve));
    const newer = state.load();

    let isOlderDone = false;
    void older.then(() => (isOlderDone = true));
    answerOld([]);
    await new Promise((resolve) => setTimeout(resolve));
    expect(isOlderDone).toBe(false);
    expect(state.publications).toBeNull();

    answerNew([steam]);
    await Promise.all([older, newer]);
    expect(state.publications).toEqual([steam]);
  });

  it.each([
    ['update_publication', (state: PublicationsState) => state.update('1', args)],
    ['set_publication_ownership', (state: PublicationsState) => state.setOwnership('1', null)],
    ['set_publication_purchase', (state: PublicationsState) => state.setPurchase('1', null)],
    ['delete_publication', (state: PublicationsState) => state.delete('1')],
    ['rename_magazine_series', (state: PublicationsState) => state.renameSeries('1', 'New')],
    [
      'create_publication',
      (state: PublicationsState) =>
        state.create({ publication: args, ownership: null, purchase: null }, null)
    ]
  ])('loads again after %s, and returns its failure', async (command, change) => {
    const state = new PublicationsState();
    expect((await change(state)).ok).toBe(true);
    expect(called()).toEqual([command, 'get_publications', 'get_magazine_series']);

    invoke.mockClear();
    answers[command] = () => Promise.reject(refusal);
    expect(await change(state)).toMatchObject({ ok: false, error: { kind: 'database' } });
    expect(called()).toEqual([command]);
    // Only a failed load goes in place of the publications
    expect(state.error).toBeNull();
  });

  it('forgets the cover of a deleted publication only', async () => {
    const state = new PublicationsState();
    answers.delete_publication = () => Promise.reject(refusal);
    await state.delete('1');
    expect(clearCachedImage).not.toHaveBeenCalled();
    answers.delete_publication = () => null;
    await state.delete('1');
    expect(clearCachedImage).toHaveBeenCalledExactlyOnceWith('1');
  });

  it('keeps a new publication whose cover could not be saved', async () => {
    const state = new PublicationsState();
    answers.create_publication = () => 'new';
    answers.upload_image_bytes = () => Promise.reject(refusal);
    const cover = { fileName: 'front.jpg', fileData: [7] };
    expect(
      await state.create({ publication: args, ownership: null, purchase: null }, cover)
    ).toEqual({
      ok: true,
      data: { id: 'new', isComplete: false }
    });
    expect(state.publications).toEqual([steam]);
  });
});
