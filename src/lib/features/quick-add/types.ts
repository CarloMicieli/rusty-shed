import type { Manufacturer, RailwayCompany, Seller } from '#lib/bindings.ts';

export type QuickAddTarget = 'manufacturer' | 'railwayCompany' | 'seller' | 'buyer';

export type QuickAddEntity = Manufacturer | RailwayCompany | Seller;

export interface QuickAddValues {
  name: string;
  websiteUrl: string;
  countryCode: string;
}
