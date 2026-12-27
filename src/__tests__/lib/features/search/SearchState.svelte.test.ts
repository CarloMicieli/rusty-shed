import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { GlobalSearchResultView } from '#lib/bindings.ts';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { SearchState } from '#lib/features/search/SearchState.svelte.ts';

const makeResult = (itemId: string): GlobalSearchResultView => ({
  railwayModelId: 'trn:railway-model:acme:1',
  source: 'collection',
  itemId,
  parentId: null,
  displayName: 'Steam locomotive',
  manufacturerName: 'ACME',
  productCode: '60100'
});

/** A command that answers when the test says so */
function delayed() {
  let answer = (_value: unknown) => {};
  invoke.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)));
  return (value: unknown) => answer(value);
}

const calls = () => invoke.mock.calls.map((call) => call.slice(0, 2));

describe('SearchState', () => {
  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue([]);
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('starts with nothing', () => {
    const search = new SearchState();
    expect(search.results).toEqual([]);
    expect(search.isLoading).toBe(false);
    expect(search.error).toBeNull();
  });

  it('has what was found', async () => {
    const results = Array.from({ length: 50 }, (_, index) => makeResult(`item-${index}`));
    const answer = delayed();
    const search = new SearchState();
    const searching = search.search('steam');
    expect(search.isLoading).toBe(true);

    answer(results);
    await searching;
    expect(search.isLoading).toBe(false);
    expect(search.results).toEqual(results);
  });

  it.each(['freight', '  freight  ', 'E.444', 'test@#$%', 'Märklin', 'a'.repeat(500)])(
    'searches the text without the spaces around it: %s',
    async (query) => {
      await new SearchState().search(query);
      expect(calls()).toEqual([['global_search', { args: { query: query.trim(), lang: 'en' } }]]);
    }
  );

  it.each(['', 'a', '   ', ' a '])(
    'finds nothing for a text that is too short: "%s"',
    async (q) => {
      invoke.mockResolvedValueOnce([makeResult('item-1')]);
      const search = new SearchState();
      await search.search('steam');

      await search.search(q);
      expect(invoke).toHaveBeenCalledOnce();
      expect(search.results).toEqual([]);
    }
  );

  it.each([
    [{ DatabaseError: { message: 'Database error', error_id: 'e-1' } }, 'database'],
    [{ code: 'ERROR_CODE' }, 'unknown'],
    [new Error('Connection failed'), 'unknown'],
    ['Unknown error', 'unknown']
  ])('keeps the reason of a failure until the next search: %o', async (reason, kind) => {
    invoke.mockRejectedValueOnce(reason);
    const search = new SearchState();
    await search.search('steam');
    expect(search.error?.kind).toBe(kind);
    expect(search.results).toEqual([]);
    expect(search.isLoading).toBe(false);

    await search.search('steam');
    expect(search.error).toBeNull();
  });

  it('ignores the answer to an older search', async () => {
    const answerFirst = delayed();
    const search = new SearchState();
    const older = search.search('old');
    invoke.mockResolvedValueOnce([makeResult('new')]);
    await search.search('new');

    answerFirst([makeResult('old')]);
    await older;
    expect(search.results.map(({ itemId }) => itemId)).toEqual(['new']);
  });

  it('forgets everything on reset, also what is still being searched', async () => {
    const answer = delayed();
    const search = new SearchState();
    const searching = search.search('steam');
    search.reset();
    expect(search.isLoading).toBe(false);

    answer([makeResult('late')]);
    await searching;
    expect(search.results).toEqual([]);
  });
});
