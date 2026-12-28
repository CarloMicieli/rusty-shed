import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { goto } from '$app/navigation';
import { page } from '$app/state';
import * as m from '#lib/paraglide/messages.js';
import type { GlobalSearchResultView } from '#lib/bindings.ts';
import SearchPage from '../../routes/search/+page.svelte';

const globalSearch = vi.hoisted(() => vi.fn());
vi.mock('#lib/bindings.ts', () => ({ commands: { globalSearch } }));

const result: GlobalSearchResultView = {
  railwayModelId: 'trn:railway-model:acme:1',
  source: 'collection',
  itemId: 'trn:collection-item:11111111-1111-1111-1111-111111111111',
  parentId: null,
  displayName: 'Test locomotive',
  manufacturerName: 'ACME',
  productCode: '60100'
};

describe('results of the global search', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    Object.assign(page, {
      url: new URL('http://localhost/search?q=locomotive')
    });
  });

  it('open the page of a collection item', async () => {
    globalSearch.mockResolvedValue({ results: [result], total: 1 });
    render(SearchPage);

    await fireEvent.click(
      await screen.findByRole('button', { name: new RegExp(m.search_source_collection()) })
    );

    expect(goto).toHaveBeenCalledWith('/collection/11111111-1111-1111-1111-111111111111');
  });

  it('open the page of a wishlist item with its full id', async () => {
    const itemId = 'trn:wishlist-item:22222222-2222-2222-2222-222222222222';
    const parentId = 'trn:wishlist:33333333-3333-3333-3333-333333333333';
    globalSearch.mockResolvedValue({
      results: [{ ...result, source: 'wishlist', itemId, parentId }],
      total: 1
    });
    render(SearchPage);

    await fireEvent.click(
      await screen.findByRole('button', { name: new RegExp(m.search_source_wishlist()) })
    );

    expect(goto).toHaveBeenCalledWith(`/wishlists/${parentId}/items/${itemId}`);
  });

  it('are counted all, and the rest is shown on request', async () => {
    const named = (displayName: string) => ({ ...result, itemId: displayName, displayName });
    globalSearch.mockResolvedValueOnce({ results: [named('First'), named('Second')], total: 3 });
    render(SearchPage);
    expect(await screen.findByText('3 results found')).toBeInTheDocument();
    expect(screen.getByText('Showing 2 of 3')).toBeInTheDocument();

    globalSearch.mockResolvedValueOnce({ results: [named('Third')], total: 3 });
    await fireEvent.click(screen.getByRole('button', { name: 'Show more' }));

    await waitFor(() => expect(screen.getByRole('button', { name: /Third/ })).toHaveFocus());
    expect(globalSearch).toHaveBeenLastCalledWith({ query: 'locomotive', lang: 'en', offset: 2 });
    expect(screen.queryByRole('button', { name: 'Show more' })).not.toBeInTheDocument();
  });
});
