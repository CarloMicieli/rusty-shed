import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { GlobalSearchResultView } from '#lib/bindings.ts';

const goto = vi.hoisted(() => vi.fn());
const globalSearch = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('#lib/bindings.ts', () => ({ commands: { globalSearch } }));

import SearchBar from '#lib/features/search/components/SearchBar.svelte';
import * as m from '#lib/paraglide/messages.js';

const makeResult = (overrides: Partial<GlobalSearchResultView> = {}): GlobalSearchResultView => ({
  railwayModelId: 'trn:railway-model:roco:88',
  source: 'collection',
  itemId: 'trn:collection-item:55555555-5555-5555-5555-555555555555',
  parentId: null,
  displayName: 'BR 88',
  manufacturerName: 'Roco',
  productCode: '60100',
  ...overrides
});

/** The field of large windows, also when the one of small windows is open */
const input = () => screen.getAllByRole('textbox')[0];
const type = (value: string) => fireEvent.input(input(), { target: { value } });

/** Types and waits for the search to start */
async function searchFor(value: string) {
  await type(value);
  await vi.advanceTimersByTimeAsync(300);
}

/** Opens the search of small windows */
async function openOverlay() {
  await fireEvent.click(screen.getByRole('button', { name: m.app_search_label() }));
  return screen.findByRole('dialog', { name: m.app_search_label() });
}

const found = (results: GlobalSearchResultView[]) => ({ results, total: results.length });

describe('SearchBar', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.useFakeTimers();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    globalSearch.mockReset();
    globalSearch.mockResolvedValue(found([]));
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it('gives both search fields a name', async () => {
    render(SearchBar);
    await openOverlay();

    expect(screen.getAllByRole('textbox', { name: m.app_search_label() })).toHaveLength(2);
  });

  it('does not search for less than 2 characters', async () => {
    render(SearchBar);
    await searchFor('a');
    expect(globalSearch).not.toHaveBeenCalled();
  });

  it('searches only for the latest text, once the user stops typing', async () => {
    render(SearchBar);
    await type('br');
    await type('E.444');
    await vi.advanceTimersByTimeAsync(299);
    expect(globalSearch).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(globalSearch).toHaveBeenCalledExactlyOnceWith({ query: 'E.444', lang: 'en', offset: 0 });
  });

  it('tells models with the same name apart by their product code', async () => {
    globalSearch.mockResolvedValue(
      found([
        makeResult({ itemId: 'a', productCode: '73042' }),
        makeResult({ itemId: 'b', productCode: '73043' })
      ])
    );
    render(SearchBar);
    await searchFor('br 88');

    const results = await screen.findAllByRole('button', { name: /^BR 88/ });
    expect(results.map((result) => result.textContent.replace(/\s+/g, ' ').trim())).toEqual([
      `BR 88 Roco 73042 · ${m.search_source_collection()}`,
      `BR 88 Roco 73043 · ${m.search_source_collection()}`
    ]);
  });

  it('ignores the answer to an older search', async () => {
    let answerOld = (_page: ReturnType<typeof found>) => {};
    globalSearch.mockImplementationOnce(() => new Promise((resolve) => (answerOld = resolve)));
    render(SearchBar);
    await searchFor('old');
    globalSearch.mockResolvedValue(found([makeResult({ displayName: 'Newest result' })]));
    await searchFor('new');
    expect(await screen.findByText('Newest result')).toBeInTheDocument();

    answerOld(found([makeResult({ displayName: 'Old result' })]));
    await vi.advanceTimersByTimeAsync(0);
    expect(screen.queryByText('Old result')).not.toBeInTheDocument();
  });

  it('opens the search page on Enter, without a list that covers it', async () => {
    globalSearch.mockResolvedValue(found([makeResult()]));
    render(SearchBar);
    await type('  br 101  ');
    await fireEvent.keyDown(input(), { key: 'Enter' });
    expect(goto).toHaveBeenCalledExactlyOnceWith('/search?q=br%20101');

    await vi.advanceTimersByTimeAsync(300);
    expect(globalSearch).not.toHaveBeenCalled();
    expect(screen.queryByText('BR 88')).not.toBeInTheDocument();
  });

  it('tells on small windows how many results there are, and opens the page with all of them', async () => {
    const results = Array.from({ length: 12 }, (_, i) => makeResult({ itemId: `item-${i}` }));
    globalSearch.mockResolvedValue({ ...found(results), total: 25 });
    render(SearchBar);
    await openOverlay();
    await searchFor('br 88');

    await fireEvent.click(
      await screen.findByRole('button', { name: m.search_show_all({ count: 25 }) })
    );
    expect(goto).toHaveBeenCalledExactlyOnceWith('/search?q=br%2088');
    await vi.advanceTimersByTimeAsync(100);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('offers no other results when all of them are shown', async () => {
    globalSearch.mockResolvedValue(found([makeResult()]));
    render(SearchBar);
    await openOverlay();
    await searchFor('br 88');

    expect(await screen.findAllByRole('button', { name: /^BR 88/ })).toHaveLength(2);
    expect(
      screen.queryByRole('button', { name: m.search_show_all({ count: 1 }) })
    ).not.toBeInTheDocument();
  });

  it('says when nothing was found', async () => {
    render(SearchBar);
    await searchFor('steam');
    expect(await screen.findByText(m.app_search_no_results())).toBeInTheDocument();
  });

  it('does not say that nothing was found when the search failed', async () => {
    globalSearch.mockRejectedValue({ DatabaseError: { message: 'boom', error_id: 'e-1' } });
    render(SearchBar);
    await searchFor('steam');
    expect(await screen.findByRole('alert')).toHaveTextContent(m.error_toast_database());
    expect(screen.queryByText(m.app_search_no_results())).not.toBeInTheDocument();
  });

  it('forgets the search on Escape', async () => {
    globalSearch.mockResolvedValue(found([makeResult()]));
    render(SearchBar);
    await searchFor('br 88');
    expect(await screen.findByText('BR 88')).toBeInTheDocument();
    await fireEvent.keyDown(input(), { key: 'Escape' });
    expect(input()).toHaveValue('');
    expect(screen.queryByText('BR 88')).not.toBeInTheDocument();
  });

  it('closes the overlay of small windows on Escape, wherever the focus is', async () => {
    globalSearch.mockResolvedValue(found([makeResult()]));
    render(SearchBar);
    const overlay = await openOverlay();
    await searchFor('br 88');
    const result = await within(overlay).findByRole('button', { name: /^BR 88/ });

    result.focus();
    await fireEvent.keyDown(result, { key: 'Escape' });

    await vi.advanceTimersByTimeAsync(100);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(input()).toHaveValue('');
  });

  it('starts in the field of the overlay of small windows', async () => {
    render(SearchBar);
    const overlay = await openOverlay();
    await vi.advanceTimersByTimeAsync(100);
    expect(within(overlay).getByRole('textbox')).toHaveFocus();
  });

  it('closes the overlay of small windows with its button', async () => {
    render(SearchBar);
    const overlay = await openOverlay();
    await fireEvent.click(within(overlay).getByRole('button', { name: m.common_close() }));
    await vi.advanceTimersByTimeAsync(100);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('does not search after it is removed', async () => {
    const { unmount } = render(SearchBar);
    await type('steam');
    unmount();
    await vi.advanceTimersByTimeAsync(300);
    expect(globalSearch).not.toHaveBeenCalled();
  });

  it.each([
    [makeResult(), '/collection/55555555-5555-5555-5555-555555555555'],
    [
      makeResult({ source: 'wishlist', itemId: 'trn:wishlist-item:2', parentId: 'trn:wishlist:3' }),
      '/wishlists/trn:wishlist:3/items/trn:wishlist-item:2'
    ]
  ])('opens the page of the chosen model (%#)', async (result, path) => {
    globalSearch.mockResolvedValue(found([result]));
    const assign = vi.spyOn(window.location, 'assign').mockImplementation(() => undefined);
    render(SearchBar);
    await searchFor('br 88');
    await fireEvent.click(await screen.findByRole('button', { name: /BR 88/ }));
    expect(assign).toHaveBeenCalledExactlyOnceWith(path);
    await waitFor(() => expect(input()).toHaveValue(''));
  });
});
