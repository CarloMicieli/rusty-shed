import { resolve } from '$app/paths';
import type { GlobalSearchResultView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

/** The page of the model that was found */
export function resultPath({ source, itemId, parentId }: GlobalSearchResultView): string {
  // Unlike the one of the collection, the page of a wishlist item takes the full id
  return source === 'collection'
    ? resolve(`collection/${itemId.split(':').pop() ?? ''}`)
    : resolve(`wishlists/${parentId ?? ''}/items/${itemId}`);
}

export function sourceLabel({ source }: GlobalSearchResultView): string {
  return source === 'collection' ? m.search_source_collection() : m.search_source_wishlist();
}
