import type {
  SceneryInventoryItemView,
  SceneryProduct,
  SceneryProductView,
  SceneryPurchaseView
} from '#lib/bindings.ts';

export function makeProduct(
  code: string,
  overrides: Partial<SceneryProductView> = {}
): SceneryProductView {
  return {
    id: `trn:scenery:faller:${code}`,
    manufacturerId: 'faller',
    manufacturerName: 'Faller',
    productCode: code,
    description: `Station ${code}`,
    details: null,
    category: null,
    scale: 'H0',
    lengthMm: null,
    widthMm: null,
    heightMm: null,
    deliveryDate: null,
    ...overrides
  };
}

export function makeItem(
  code: string,
  quantity: number,
  overrides: Partial<SceneryProductView> = {}
): SceneryInventoryItemView {
  return { product: makeProduct(code, overrides), quantity };
}

export function makePurchase(id: string, code: string, date: string): SceneryPurchaseView {
  return {
    id,
    product: makeProduct(code),
    quantity: 2,
    price: { amount: 5001, currency: 'EUR' },
    sellerId: null,
    sellerName: null,
    purchaseDate: date
  };
}

export function makeFullProduct(overrides: Partial<SceneryProduct> = {}): SceneryProduct {
  return {
    id: 'trn:scenery:faller:110',
    manufacturerId: 'faller',
    productCode: '110',
    category: null,
    scale: 'H0',
    lengthMm: 300,
    widthMm: null,
    heightMm: null,
    deliveryDate: '2024/Q2',
    translations: [
      { lang: 'en', description: 'Station', details: 'Laser cut' },
      { lang: 'de', description: 'Bahnhof', details: null }
    ],
    ...overrides
  };
}
