import type { MonetaryAmount, PurchaseCondition } from '#lib/bindings.ts';

/**
 * Model categories for placeholder icon selection
 */
export type ModelCategory =
  | 'SteamLocomotive'
  | 'ElectricLocomotive'
  | 'DieselLocomotive'
  | 'Wagon'
  | 'PassengerCar'
  | 'FreightCar'
  | 'Railcar'
  | 'TrainSet'
  | 'Unknown';

/**
 * Digital features for overlay badges
 */
export type DigitalFeature =
  | 'Sound' // Speaker icon overlay
  | 'DCC' // Digital Command Control (bolt icon)
  | 'Smoke' // Smoke generator
  | 'Light'; // Interior/exterior lighting

/**
 * Railway model data for display in the card
 */
export interface RailwayModelCardData {
  /** Unique identifier for the model */
  id: string;
  /** Its logo is shown when it has one */
  manufacturerId?: string | null;
  /** Manufacturer name (e.g., "A.C.M.E.", "Märklin") */
  manufacturer: string | null;
  /** The company of all the vehicles, or null when they have several */
  railwayCompany?: { id: string; name: string } | null;
  /** Manufacturer's product code (e.g., "1236", "H0-2047") */
  productCode: string | null;
  /** Short description or display title for the model */
  description?: string | null;
  /** Optional series designation (e.g., "Class 140", "BR 01") */
  series?: string | null;
  /** Model category for classification */
  category?: ModelCategory | null;
  /** Model scale (e.g., "H0", "N", "TT", "Z") */
  scale: string | null;
  /** Power method (e.g., "DC", "AC", "DCC") */
  powerMethod: string | null;
  /** Purchase condition (NEW / PRE_OWNED) */
  condition?: PurchaseCondition | null;
  /** Historical era classification (e.g., "III", "IV", "V") */
  era: string | null;
  /** Purchase date (ISO 8601 format: "YYYY-MM-DD") */
  purchaseDate: string | null;
  /** Purchase price */
  price?: MonetaryAmount | null;
  /** Whether the collection item is sold */
  isSold?: boolean;
  /** URL to model photo/image */
  photoUrl: string | null;
  /** Number of units in the set (e.g., 3 for a 3-car train set) */
  unitCount: number | null;
  /** Digital features available on the model */
  digitalFeatures: DigitalFeature[];
}
