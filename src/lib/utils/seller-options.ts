import type { SellerView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import type { SelectOption } from '#lib/types/select-option.ts';

/** A seller that was just created has no `isFavourite`: it isn't one yet */
type SellerChoice = Pick<SellerView, 'id' | 'name'> & { isFavourite?: boolean };

const byName = <T extends { name: string }>(a: T, b: T) => a.name.localeCompare(b.name);

/** Favourites first, and both parts by name */
export function favouritesFirst<T extends { name: string; isFavourite?: boolean }>(
  sellers: readonly T[]
): { favourites: T[]; others: T[] } {
  return {
    favourites: sellers.filter(({ isFavourite }) => isFavourite).sort(byName),
    others: sellers.filter(({ isFavourite }) => !isFavourite).sort(byName)
  };
}

/** The choices of every field for a seller. They have headings only when there are favourites. */
export function sellerOptions(sellers: readonly SellerChoice[]): SelectOption[] {
  const { favourites, others } = favouritesFirst(sellers);
  if (favourites.length === 0) return others.map(({ id, name }) => ({ value: id, label: name }));

  const favouritesGroup = m.seller_options_favourites();
  const othersGroup = m.seller_options_others();
  return [
    ...favourites.map(({ id, name }) => ({
      value: id,
      label: name,
      isFavourite: true,
      group: favouritesGroup
    })),
    ...others.map(({ id, name }) => ({ value: id, label: name, group: othersGroup }))
  ];
}
