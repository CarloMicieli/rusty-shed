/**
 * Form state types for adding a railway model to the collection.
 * These types represent the UI form state before transformation to backend command args.
 */

import type {
  AvailabilityStatus,
  Currency,
  LocalizedText_Serialize,
  RollingStockCategory,
  RollingStockDetails_Serialize,
  ServiceLevel
} from '#lib/bindings.ts';

/**
 * What the catalogue says about a model beyond the fields of the form.
 * It only applies to the manufacturer and product code it was retrieved for.
 */
export interface CatalogueExtras {
  manufacturerId: string;
  productCode: string;
  /** The text the form was filled in with */
  description: string;
  /** The same text in every language the catalogue has it in */
  descriptions: LocalizedText_Serialize;
  details: LocalizedText_Serialize;
  deliveryDate: string | null;
  availabilityStatus: AvailabilityStatus | null;
}

// Superforms only finds the errors of a field in a type, not in an interface

/**
 * Form state for adding a railway model to collection.
 * Managed via Svelte 5 $state rune in the drawer component.
 */
export type AddModelFormState = {
  // Railway Model fields
  manufacturerId: string | null;
  productCode: string;
  description: string;
  category: string | null;
  scale: string | null;
  powerMethod: string | null;
  epoch: string | null;

  // Rolling stocks (dynamic list)
  rollingStocks: RollingStockFormEntry[];

  /** Set by a catalogue lookup */
  catalogue: CatalogueExtras | null;

  // Purchase info (optional section)
  purchase: PurchaseFormState;
};

/** A real vehicle that is only known by its description */
export interface NewPrototype {
  railwayCompanyId: string;
  seriesCode: string;
  series: string | null;
}

/**
 * Form state for a single rolling stock entry.
 * Supports add/remove operations in the UI.
 */
export type RollingStockFormEntry = {
  /** Client-side unique ID for list keying */
  uid: string;

  /** The real vehicle; null while it is not chosen or not in the library */
  prototypeId: string | null;

  /** What the catalogue says of a vehicle that is not in the library: saving adds it */
  newPrototype: NewPrototype | null;

  /** Kind of a new prototype (locomotive, passenger car, etc.) */
  category: RollingStockCategory | null;

  liveryId: string | null;

  /** Name of a livery that is not in the library: saving adds it */
  newLivery: string | null;

  /** The type, when it differs from the prototype; that of the prototype itself when it is new */
  type: string;

  /** The class, when it differs from the prototype; that of the prototype itself when it is new */
  serviceLevel: ServiceLevel | '';

  /** Nickname of this vehicle, when it differs from the prototype */
  friendlyName: string;

  /** Road/running number (optional) */
  roadNumber: string;

  /** Characteristics set by a catalogue lookup, shown but not edited in the form */
  details: RollingStockDetails_Serialize | null;
};

/**
 * Form state for optional purchase information.
 * All fields are optional except when the user wants to record a purchase.
 */
export interface PurchaseFormState {
  /** Seller from whom the model was purchased */
  sellerId: string | null;

  /** Purchase price amount (integer cents) */
  priceAmount: number | null;

  /** Currency code (default: user preference or "EUR") */
  priceCurrency: Currency;

  /** Purchase condition (NEW, PRE_OWNED) */
  purchaseCondition: string | null;

  /** Physical/mechanical condition of the model */
  modelCondition: string | null;

  /** Condition of the original box */
  boxCondition: string | null;

  /** Free-form notes */
  notes: string;

  /** Date of purchase or preorder placement (YYYY-MM-DD) */
  purchaseDate: string;

  /** Purchase type: "STANDARD" (default) or "PREORDER" */
  purchaseType: 'STANDARD' | 'PREORDER';

  /** Deposit amount paid for preorders (integer cents) */
  depositAmount: number | null;

  /** Currency code for the deposit */
  depositCurrency: string | null;

  /** Total preorder price in integer cents */
  preorderTotalAmount: number | null;

  /** Currency code for the total preorder price */
  preorderTotalCurrency: string | null;

  /** Expected delivery date for preorders (YYYY-MM-DD) */
  expectedDate: string | null;
}
