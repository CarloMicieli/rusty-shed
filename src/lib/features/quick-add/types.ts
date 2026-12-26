import type { Manufacturer, Seller } from '#lib/bindings.ts';

export type QuickAddTarget = 'manufacturer' | 'seller' | 'buyer';
export type QuickAddMode = 'QUICK' | 'FULL';

export type QuickAddEntity = Manufacturer | Seller;

export interface QuickAddValues {
  name: string;
  websiteUrl: string;
  countryCode: string;
}
