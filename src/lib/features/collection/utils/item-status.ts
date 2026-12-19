import * as m from '$lib/paraglide/messages.js';
import type { CollectionItemView } from '$lib/bindings';
import { isSoldItem } from './cardDataMapper';

export function itemStatusLabel(item: CollectionItemView): string {
  if (isSoldItem(item.purchaseInfo, item.removedDate)) return m.collection_item_status_sold();
  if (item.purchaseInfo?.kind === 'preOrdered') return m.collection_item_status_preordered();
  return m.collection_filter_status_active();
}

/** Railway companies of every vehicle in the item, without repeats */
export function itemCompanies(item: CollectionItemView): string {
  const names = item.rollingStocks.flatMap((rs) => rs.railwayCompanyName ?? []);
  return [...new Set(names)].join(', ');
}
