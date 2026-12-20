import type { DigitalRollingStockView, InstallableRollingStockView } from '$lib/bindings';

export function makeInstallable(
  id: string,
  overrides: Partial<InstallableRollingStockView> = {}
): InstallableRollingStockView {
  return {
    owned_rolling_stock_id: `trn:owned-rolling-stock:${id}`,
    category: 'LOCOMOTIVE',
    railway_company_name: 'FS',
    road_number: id,
    series_code: 'E.656',
    has_decoder: false,
    dcc_interface: 'NEM_652',
    control: 'DCC_READY',
    description: 'Electric locomotive',
    collection_item_id: `trn:collection-item:${id}`,
    railway_model_id: `trn:railway-model:${id}`,
    ...overrides
  };
}

export function makeDigital(
  id: string,
  overrides: Partial<DigitalRollingStockView> = {}
): DigitalRollingStockView {
  return {
    id: `trn:owned-rolling-stock:${id}`,
    owned_rolling_stock_id: `trn:owned-rolling-stock:${id}`,
    dcc_address: 3,
    decoder: {
      id: 'trn:decoder:esu:58410',
      manufacturer: 'ESU',
      product_code: '58410',
      decoder_type: 'SOUND',
      protocol: 'DCC',
      decoder_interface: 'NEM_652'
    },
    category: 'LOCOMOTIVE',
    railway_company_name: 'FS',
    scale: 'H0',
    power_method: 'DC',
    road_number: id,
    series_code: 'E.444',
    description: 'Express locomotive',
    collection_item_id: `trn:collection-item:${id}`,
    railway_model_id: `trn:railway-model:${id}`,
    ...overrides
  };
}
