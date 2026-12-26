import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { collectionState } from '#lib/features/collecting/index.ts';
import { PrototypeLibrary } from '#lib/features/prototypes/PrototypeLibrary.svelte.ts';
import { e646, e656 } from '../lib/features/prototypes/fixtures';

const commandNames = () => invoke.mock.calls.map(([command]) => command);

describe('PrototypeLibrary', () => {
  beforeEach(() => {
    vi.restoreAllMocks();
    invoke.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    invoke.mockResolvedValue([]);
  });

  it('waits for the newest load, and ignores an older answer', async () => {
    let answerFirst = (_value: unknown) => {};
    invoke.mockImplementationOnce(() => new Promise((resolve) => (answerFirst = resolve)));
    const library = new PrototypeLibrary();
    const first = library.load();

    invoke.mockResolvedValueOnce([e656]);
    await library.load();
    answerFirst([e646]);
    await first;

    expect(library.prototypes).toEqual([e656]);
  });

  it('loads again and marks the collection as out of date once a change is saved', async () => {
    const invalidate = vi.spyOn(collectionState, 'invalidate');
    invoke.mockResolvedValueOnce(null);

    expect(await new PrototypeLibrary().deleteLivery('livery-1')).toEqual({ ok: true, data: null });
    expect(commandNames()).toEqual(['delete_livery', 'get_prototypes', 'get_liveries']);
    expect(invalidate).toHaveBeenCalledOnce();
  });

  it('returns why a change was refused, and loads nothing', async () => {
    const invalidate = vi.spyOn(collectionState, 'invalidate');
    invoke.mockRejectedValueOnce({ Conflict: { message: 'taken', error_id: 'e1' } });

    expect(await new PrototypeLibrary().createLivery('fs', { en: 'Red' })).toMatchObject({
      ok: false,
      error: { kind: 'conflict' }
    });
    expect(commandNames()).toEqual(['create_livery']);
    expect(invalidate).not.toHaveBeenCalled();
  });
});
