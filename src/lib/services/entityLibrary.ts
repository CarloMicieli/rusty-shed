import { commands, type Manufacturer, type SellerView } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import { mapSellerToForm, type FormSeller } from './sellerAdapter';

export interface LibraryEntityRow {
  id: string;
  name: string;
  countryCode: string | null;
  websiteUrl?: string | null;
  usageCount: number;
  isSystemSeeded: boolean;
  /** All stored values of a seller, so an edit can keep the ones its form doesn't show. */
  seller?: FormSeller;
}

function mapManufacturer(row: Manufacturer): LibraryEntityRow {
  return {
    id: row.id,
    name: row.name,
    countryCode: row.countryCode ?? null,
    websiteUrl: row.websiteUrl ?? null,
    usageCount: row.usageCount,
    isSystemSeeded: row.isSystemSeeded
  };
}

function mapSeller(row: SellerView): LibraryEntityRow {
  return {
    id: row.id,
    name: row.name,
    countryCode: row.address?.country ?? null,
    websiteUrl: row.websiteUrl ?? null,
    usageCount: row.usageCount,
    isSystemSeeded: row.isSystemSeeded,
    seller: mapSellerToForm(row)
  };
}

export function getManufacturers(): Promise<SafeResult<LibraryEntityRow[]>> {
  return safeCmd(async () => (await commands.getManufacturers()).map(mapManufacturer));
}

export function getSellers(): Promise<SafeResult<LibraryEntityRow[]>> {
  return safeCmd(async () => (await commands.getSellers()).map(mapSeller));
}
