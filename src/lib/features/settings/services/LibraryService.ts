import {
  commands,
  type Manufacturer,
  type ManufacturerMergeResult,
  type RailwayCompany,
  type Seller,
  type SellerMergeResult,
  type SellerView
} from '#lib/bindings.ts';
import type { QuickAddValues } from '#lib/features/quick-add/index.ts';
import { mapFormToUpdatePayload, mapSellerToForm } from '#lib/services/sellerAdapter.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import { byName } from '#lib/utils/favourite-options.ts';
import type { LibraryEntityRow } from '../library-types';

const cleaned = ({ name, websiteUrl, countryCode }: QuickAddValues) => ({
  name: name.trim(),
  websiteUrl: websiteUrl.trim() || null,
  countryCode: countryCode.trim().toUpperCase() || null
});

const manufacturerRow = (row: Manufacturer): LibraryEntityRow => ({
  id: row.id,
  name: row.name,
  countryCode: row.countryCode ?? null,
  websiteUrl: row.websiteUrl ?? null,
  usageCount: row.usageCount,
  isSystemSeeded: row.isSystemSeeded,
  isFavourite: row.isFavourite
});

const railwayCompanyRow = (row: RailwayCompany): LibraryEntityRow => ({
  id: row.id,
  name: row.name,
  countryCode: row.countryCode ?? null,
  usageCount: row.usageCount,
  isSystemSeeded: !row.isCustom,
  isFavourite: row.isFavourite,
  isMergeable: false
});

const sellerRow = (row: SellerView): LibraryEntityRow => ({
  id: row.id,
  name: row.name,
  countryCode: row.address?.country ?? null,
  websiteUrl: row.websiteUrl ?? null,
  usageCount: row.usageCount,
  isSystemSeeded: row.isSystemSeeded,
  isFavourite: row.isFavourite,
  seller: mapSellerToForm(row)
});

export function getManufacturers(): Promise<SafeResult<LibraryEntityRow[]>> {
  return safeCmd(async () => (await commands.getManufacturers()).map(manufacturerRow).sort(byName));
}

export function getRailwayCompanies(): Promise<SafeResult<LibraryEntityRow[]>> {
  return safeCmd(async () =>
    (await commands.getRailwayCompanies()).map(railwayCompanyRow).sort(byName)
  );
}

export function getSellers(): Promise<SafeResult<LibraryEntityRow[]>> {
  return safeCmd(async () => (await commands.getSellers()).map(sellerRow).sort(byName));
}

export function updateManufacturer(
  { id }: LibraryEntityRow,
  values: QuickAddValues
): Promise<SafeResult<Manufacturer>> {
  return safeCmd(() => commands.updateManufacturer({ id, ...cleaned(values) }));
}

export function updateRailwayCompany(
  { id }: LibraryEntityRow,
  values: QuickAddValues
): Promise<SafeResult<RailwayCompany>> {
  const { name, countryCode } = cleaned(values);
  return safeCmd(() => commands.updateRailwayCompany(id, { name, countryCode }));
}

export function updateSeller(
  { id, seller }: LibraryEntityRow,
  values: QuickAddValues
): Promise<SafeResult<Seller>> {
  // The update replaces the whole seller: start from the stored values the form doesn't show
  const payload = mapFormToUpdatePayload({
    sellerType: 'SHOP',
    ...seller,
    id,
    ...cleaned(values)
  });
  return safeCmd(() => commands.updateSeller(payload));
}

export function setManufacturerFavourite(
  id: string,
  isFavourite: boolean
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setManufacturerFavourite(id, isFavourite));
}

export function setRailwayCompanyFavourite(
  id: string,
  isFavourite: boolean
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setRailwayCompanyFavourite(id, isFavourite));
}

export function setSellerFavourite(id: string, isFavourite: boolean): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setSellerFavourite(id, isFavourite));
}

export function deleteManufacturer(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteManufacturer(id));
}

export function deleteRailwayCompany(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteRailwayCompany(id));
}

export function deleteSeller(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteSeller(id));
}

/** Everything that used the source uses the target afterwards, and the source is deleted */
export function mergeManufacturers(
  sourceId: string,
  targetId: string
): Promise<SafeResult<ManufacturerMergeResult>> {
  return safeCmd(() => commands.mergeManufacturers({ sourceId, targetId }));
}

export function mergeSellers(
  sourceId: string,
  targetId: string
): Promise<SafeResult<SellerMergeResult>> {
  return safeCmd(() => commands.mergeSellers({ sourceId, targetId }));
}
