import type { Manufacturer, RailwayCompany, SellerView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import type { SelectOption } from '#lib/types/select-option.ts';

/** One that was just created has no `isFavourite`: it isn't one yet */
type Choice<T extends { id: string; name: string }> = Pick<T, 'id' | 'name'> & {
  isFavourite?: boolean;
};

export type ManufacturerChoice = Choice<Manufacturer>;

/** Saves a manufacturer that has only a name yet. A refusal says why. */
export type CreateManufacturer = (
  name: string
) => Promise<{ ok: true; created: ManufacturerChoice } | { ok: false; message: string }>;

interface Headings {
  favourites: string;
  others: string;
}

/** Alphabetical, whatever the case and the accents. The database compares bytes instead. */
export const byName = <T extends { name: string }>(a: T, b: T): number =>
  a.name.localeCompare(b.name, undefined, { numeric: true });

/** Favourites first, and both parts by name */
export function favouritesFirst<T extends { name: string; isFavourite?: boolean }>(
  choices: readonly T[]
): { favourites: T[]; others: T[] } {
  return {
    favourites: choices.filter(({ isFavourite }) => isFavourite).sort(byName),
    others: choices.filter(({ isFavourite }) => !isFavourite).sort(byName)
  };
}

export const sellerHeadings = (): Headings => ({
  favourites: m.seller_options_favourites(),
  others: m.seller_options_others()
});

export const manufacturerHeadings = (): Headings => ({
  favourites: m.manufacturer_options_favourites(),
  others: m.manufacturer_options_others()
});

const railwayCompanyHeadings = (): Headings => ({
  favourites: m.railway_company_options_favourites(),
  others: m.railway_company_options_others()
});

/** They have headings only when there are favourites */
function favouriteOptions<T extends { name: string; isFavourite?: boolean }>(
  choices: readonly T[],
  headings: Headings,
  toOption: (choice: T) => SelectOption
): SelectOption[] {
  const { favourites, others } = favouritesFirst(choices);
  if (favourites.length === 0) return others.map(toOption);

  return [
    ...favourites.map((choice) => ({
      ...toOption(choice),
      isFavourite: true,
      group: headings.favourites
    })),
    ...others.map((choice) => ({ ...toOption(choice), group: headings.others }))
  ];
}

const nameOption = ({ id, name }: { id: string; name: string }): SelectOption => ({
  value: id,
  label: name
});

/** The choices of every field for a seller */
export function sellerOptions(sellers: readonly Choice<SellerView>[]): SelectOption[] {
  return favouriteOptions(sellers, sellerHeadings(), nameOption);
}

/** The choices of every field for a manufacturer */
export function manufacturerOptions(manufacturers: readonly ManufacturerChoice[]): SelectOption[] {
  return favouriteOptions(manufacturers, manufacturerHeadings(), nameOption);
}

/** The choices of every field for a railway company, with their countries */
export function railwayCompanyOptions(companies: readonly RailwayCompany[]): SelectOption[] {
  return favouriteOptions(companies, railwayCompanyHeadings(), (company) => ({
    ...nameOption(company),
    countryCode: company.countryCode
  }));
}
