import type { DepotRollingStockView } from '#lib/bindings.ts';

export function makeVehicle(
  id: string,
  overrides: Partial<DepotRollingStockView> = {}
): DepotRollingStockView {
  return {
    id: `trn:owned-rolling-stock:${id}`,
    collectionItemId: `trn:collection-item:${id}`,
    railwayModelId: `trn:railway-model:${id}`,
    description: 'Electric locomotive',
    seriesCode: 'E.444',
    series: null,
    roadNumber: '001',
    depot: null,
    category: 'LOCOMOTIVE',
    manufacturerName: 'ACME',
    productCode: '60100',
    control: 'DCC_READY',
    livery: 'Grey',
    railwayCompanyName: 'FS',
    epoch: 'IV',
    scale: 'H0',
    dccAddress: null,
    ...overrides
  };
}
