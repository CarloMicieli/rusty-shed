import type {
  SpareProductHistoryView,
  SpareProductView,
  SparePurchaseView
} from '#lib/bindings.ts';

export function makeSpareProduct(
  id: string,
  overrides: Partial<SpareProductView> = {}
): SpareProductView {
  return {
    id,
    name: `Couplers ${id}`,
    manufacturerId: 'roco',
    manufacturerName: 'Roco',
    productCode: null,
    description: null,
    partType: 'COUPLERS',
    packageSize: 50,
    stock: 96,
    ...overrides
  };
}

export function makeSparePurchase(overrides: Partial<SparePurchaseView> = {}): SparePurchaseView {
  return {
    id: 'purchase',
    quantity: 2,
    packageSize: 50,
    unitPrice: { amount: 800, currency: 'EUR' },
    totalPrice: { amount: 1600, currency: 'EUR' },
    sellerId: 'shop',
    sellerName: 'Shop',
    purchaseDate: '2026-01-10',
    ...overrides
  };
}

/** 2 packages of 50 pieces bought, 4 pieces used */
export function makeHistory(product: SpareProductView): SpareProductHistoryView {
  return {
    product,
    purchases: [makeSparePurchase()],
    movements: [
      {
        id: 'used',
        kind: 'MAINTENANCE',
        quantity: -4,
        date: '2026-02-01',
        maintenanceCardId: 'card'
      },
      {
        id: 'bought',
        kind: 'PURCHASE',
        quantity: 100,
        date: '2026-01-10',
        maintenanceCardId: null
      }
    ]
  };
}

/** What the backend answers when a stock would go below zero */
export function stockError(code: string, available: number, missing: number) {
  return {
    ValidationError: {
      fields: {
        quantity: [
          {
            code,
            message: 'quantity: not enough',
            params: {
              available: { type: 'Number', value: available },
              missing: { type: 'Number', value: missing }
            }
          }
        ]
      },
      error_id: 'x'
    }
  };
}
