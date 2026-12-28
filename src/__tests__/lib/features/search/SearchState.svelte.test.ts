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

const found = (results: GlobalSearchResultView[], total = results.length) => ({ results, total });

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
    invoke.mockResolvedValue(found([]));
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

    answer(found(results, 120));
    await searching;
    expect(search.isLoading).toBe(false);
    expect(search.results).toEqual(results);
    expect(search.total).toBe(120);
    expect(search.hasMore).toBe(true);
  });

  it.each(['freight', '  freight  ', 'E.444', 'test@#$%', 'Märklin', 'a'.repeat(500)])(
    'searches the text without the spaces around it: %s',
    async (query) => {
      await new SearchState().search(query);
      expect(calls()).toEqual([
        ['global_search', { args: { query: query.trim(), lang: 'en', offset: 0 } }]
      ]);
    }
  );

  it.each(['', 'a', '   ', ' a '])(
    'finds nothing for a text that is too short: "%s"',
    async (q) => {
      invoke.mockResolvedValueOnce(found([makeResult('item-1')]));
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
    invoke.mockResolvedValueOnce(found([makeResult('new')]));
    await search.search('new');

    answerFirst(found([makeResult('old')]));
    await older;
    expect(search.results.map(({ itemId }) => itemId)).toEqual(['new']);
  });

  it('forgets everything on reset, also what is still being searched', async () => {
    const answer = delayed();
    const search = new SearchState();
    const searching = search.search('steam');
    search.reset();
    expect(search.isLoading).toBe(false);

    answer(found([makeResult('late')]));
    await searching;
    expect(search.results).toEqual([]);
  });

  describe('loadMore', () => {
    const ids = (search: SearchState) => search.results.map(({ itemId }) => itemId);

    async function searched(): Promise<SearchState> {
      invoke.mockResolvedValueOnce(found([makeResult('1'), makeResult('2')], 4));
      const search = new SearchState();
      await search.search(' steam ');
      return search;
    }

    it('adds the next results, without the ones that come again', async () => {
      const search = await searched();
      invoke.mockResolvedValueOnce(found([makeResult('2'), makeResult('3')], 3));
      await search.loadMore();

      expect(calls()[1]).toEqual([
        'global_search',
        { args: { query: 'steam', lang: 'en', offset: 2 } }
      ]);
      expect(ids(search)).toEqual(['1', '2', '3']);
      expect(search.hasMore).toBe(false);

      await search.loadMore();
      expect(invoke).toHaveBeenCalledTimes(2);
    });

    it('stops when nothing is left, even if there should be more', async () => {
      const search = await searched();
      invoke.mockResolvedValueOnce(found([], 4));
      await search.loadMore();
      expect(search.hasMore).toBe(false);
    });

    it('keeps the results when it fails, and can be tried again', async () => {
      const search = await searched();
      invoke.mockRejectedValueOnce(new Error('locked'));
      await search.loadMore();
      expect(search.moreError?.kind).toBe('unknown');
      expect(search.error).toBeNull();
      expect(ids(search)).toEqual(['1', '2']);

      invoke.mockResolvedValueOnce(found([makeResult('3'), makeResult('4')], 4));
      await search.loadMore();
      expect(search.moreError).toBeNull();
      expect(ids(search)).toEqual(['1', '2', '3', '4']);
    });

    it('asks once at a time, and ignores the answer after another search', async () => {
      const search = await searched();
      const answer = delayed();
      const loading = search.loadMore();
      void search.loadMore();
      expect(invoke).toHaveBeenCalledTimes(2);

      invoke.mockResolvedValueOnce(found([makeResult('new')]));
      await search.search('new');
      answer(found([makeResult('3')], 4));
      await loading;
      expect(ids(search)).toEqual(['new']);
      expect(search.isLoadingMore).toBe(false);
    });
  });
});
