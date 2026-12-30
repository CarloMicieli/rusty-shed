import { commands, type Manufacturer, type RailwayCompany, type Seller } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import type { QuickAddValues } from '../types';

export function createManufacturer({
  name,
  websiteUrl,
  countryCode
}: QuickAddValues): Promise<SafeResult<Manufacturer>> {
  return safeCmd(() =>
    commands.createManufacturer({
      name: name.trim(),
      websiteUrl: websiteUrl.trim() || null,
      countryCode: countryCode || null
    })
  );
}

export function createRailwayCompany({
  name,
  countryCode
}: QuickAddValues): Promise<SafeResult<RailwayCompany>> {
  return safeCmd(() =>
    commands.createRailwayCompany({ name: name.trim(), countryCode: countryCode || null })
  );
}

/** The form asks only for what a new seller needs, so the rest is empty */
export function createSeller({
  name,
  websiteUrl,
  countryCode
}: QuickAddValues): Promise<SafeResult<Seller>> {
  return safeCmd(() =>
    commands.createSeller({
      name: name.trim(),
      sellerType: 'SHOP',
      email: null,
      phone: null,
      websiteUrl: websiteUrl.trim() || null,
      streetAddress: null,
      extendedAddress: null,
      city: null,
      stateRegion: null,
      postalCode: null,
      countryCode: countryCode || null
    })
  );
}
