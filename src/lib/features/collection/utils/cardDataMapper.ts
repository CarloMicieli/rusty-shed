import type {
  CollectionItemView,
  OwnedRollingStockView,
  Category,
  PurchaseInfo,
  MonetaryAmount
} from '#lib/bindings.ts';

import type {
  RailwayModelCardData,
  ModelCategory,
  DigitalFeature
} from '#lib/components/RailwayModelPreviewCard.svelte';

/**
 * Transform a CollectionItemView into the props shape expected by RailwayModelPreviewCard.
 */
export function collectionItemToCardData(item: CollectionItemView): RailwayModelCardData {
  const { railwayModel, purchaseInfo, rollingStocks } = item;

  return {
    id: railwayModel.railwayModelId,
    manufacturer: railwayModel.manufacturer,
    productCode: railwayModel.productCode,
    description: railwayModel.description,
    // eslint-disable-next-line @typescript-eslint/no-unsafe-assignment
    category: mapCategory(railwayModel.category),
    scale: railwayModel.scale,
    powerMethod: railwayModel.powerMethod,
    condition: item.purchaseCondition,
    era: railwayModel.epoch,
    purchaseDate: extractPurchaseDate(purchaseInfo),
    price: extractPurchasePrice(purchaseInfo),
    isSold: isSoldItem(purchaseInfo),
    photoUrl: null,
    unitCount: rollingStocks.length > 1 ? rollingStocks.length : null,
    digitalFeatures: extractDigitalFeatures(rollingStocks)
  };
}

export function isSoldItem(purchaseInfo: PurchaseInfo | null | undefined): boolean {
  return purchaseInfo?.kind === 'sold';
}

type ItemLifecycle = Pick<CollectionItemView, 'purchaseInfo' | 'removedDate'>;

/** Deleted by the user. Selling also sets the removed date, but a sold model stays visible. */
export function isDeletedItem(item: ItemLifecycle): boolean {
  return item.removedDate != null && !isSoldItem(item.purchaseInfo);
}

/** On the shelf: arrived, and neither sold nor deleted */
export function isOwnedItem(item: ItemLifecycle): boolean {
  return (
    item.removedDate == null &&
    !isSoldItem(item.purchaseInfo) &&
    item.purchaseInfo?.kind !== 'preOrdered'
  );
}

/**
 * Map a backend Category enum value to the frontend ModelCategory type.
 *
 * OwnedRollingStockView does not carry locomotive-subtype information,
 * so LOCOMOTIVES always maps to 'SteamLocomotive' as a safe default.
 */
export function mapCategory(category: Category | null): ModelCategory {
  if (!category) return 'Unknown';

  switch (category) {
    case 'FREIGHT_CARS':
      return 'FreightCar';
    case 'PASSENGER_CARS':
      return 'PassengerCar';
    case 'TRAIN_SETS':
    case 'STARTER_SETS':
    case 'ELECTRIC_MULTIPLE_UNITS':
      return 'TrainSet';
    case 'RAILCARS':
      return 'Railcar';
    case 'LOCOMOTIVES':
      return 'SteamLocomotive';
    default:
      return 'Unknown';
  }
}

/**
 * Extract digital feature flags from a list of owned rolling stock.
 *
 * Detection rules:
 * - Sound: control === 'DCC_SOUND'
 * - DCC:   control is set and not 'NO_DCC', OR digital setup present
 */
export function extractDigitalFeatures(rollingStocks: OwnedRollingStockView[]): DigitalFeature[] {
  const features = new Set<DigitalFeature>();

  for (const unit of rollingStocks) {
    if (unit.control === 'DCC_SOUND') {
      features.add('Sound');
    }

    if ((unit.control && unit.control !== 'NO_DCC') || unit.digital !== null) {
      features.add('DCC');
    }
  }

  return Array.from(features);
}

/**
 * Extract the purchase date from the PurchaseInfo discriminated union.
 *
 * Returns null for sold items, pre-orders without a date, or missing info.
 */
export function extractPurchaseDate(purchaseInfo: PurchaseInfo | null | undefined): string | null {
  if (!purchaseInfo) return null;

  switch (purchaseInfo.kind) {
    case 'purchased':
      return purchaseInfo.data.purchaseDate;
    case 'preOrdered':
      return purchaseInfo.data.orderDate ?? null;
    case 'sold':
      return null;
    default:
      return null;
  }
}

export function extractPurchasePrice(
  purchaseInfo: PurchaseInfo | null | undefined
): MonetaryAmount | null {
  if (!purchaseInfo) return null;

  switch (purchaseInfo.kind) {
    case 'purchased':
      return purchaseInfo.data.price ?? null;
    case 'sold':
      return purchaseInfo.data.purchasePrice ?? purchaseInfo.data.salePrice;
    case 'preOrdered':
      return purchaseInfo.data.totalPrice;
    default:
      return null;
  }
}
