import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import { goto } from '$app/navigation';
import { page } from '$app/stores';
import * as m from '$lib/paraglide/messages.js';
import type { GlobalSearchResultView } from '$lib/bindings';
import SearchPage from '../../routes/search/+page.svelte';

const service = vi.hoisted(() => ({
  results: [] as GlobalSearchResultView[],
  isLoading: false,
  error: null,
  search: vi.fn(),
  reset: vi.fn()
}));

vi.mock('$lib/features/search', () => ({ setSearchContext: () => service }));

const result: GlobalSearchResultView = {
  railwayModelId: 'trn:railway-model:acme:1',
  source: 'collection',
  itemId: 'trn:collection-item:11111111-1111-1111-1111-111111111111',
  parentId: null,
  displayName: 'Test locomotive',
  manufacturerName: 'ACME'
};

describe('results of the global search', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    (page as unknown as { set(value: unknown): void }).set({
      url: new URL('http://localhost/search?q=locomotive')
    });
  });

  it('open the page of a collection item', async () => {
    service.results = [result];
    render(SearchPage);

    await fireEvent.click(
      screen.getByRole('button', { name: new RegExp(m.search_source_collection()) })
    );

    expect(goto).toHaveBeenCalledWith('/collection/11111111-1111-1111-1111-111111111111');
  });

  it('open the page of a wishlist item with its full id', async () => {
    const itemId = 'trn:wishlist-item:22222222-2222-2222-2222-222222222222';
    const parentId = 'trn:wishlist:33333333-3333-3333-3333-333333333333';
    service.results = [{ ...result, source: 'wishlist', itemId, parentId }];
    render(SearchPage);

    await fireEvent.click(
      screen.getByRole('button', { name: new RegExp(m.search_source_wishlist()) })
    );

    expect(goto).toHaveBeenCalledWith(`/wishlists/${parentId}/items/${itemId}`);
  });
});
