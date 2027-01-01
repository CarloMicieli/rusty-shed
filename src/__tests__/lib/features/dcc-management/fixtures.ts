import type {
  DecoderPurchaseView,
  DecoderStockView,
  DigitalRollingStockView,
  InstallableRollingStockView
} from '#lib/bindings.ts';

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
    scale: 'H0',
    epoch: 'IV',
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
    decoder_from_stock: false,
    category: 'LOCOMOTIVE',
    railway_company_name: 'FS',
    scale: 'H0',
    epoch: 'IV',
    power_method: 'DC',
    road_number: id,
    series_code: 'E.444',
    description: 'Express locomotive',
    collection_item_id: `trn:collection-item:${id}`,
    railway_model_id: `trn:railway-model:${id}`,
    ...overrides
  };
}

export function makeStock(
  code: string,
  available: number,
  installed = 0,
  decoder_interface: DecoderStockView['decoder']['decoder_interface'] = 'NEM_652'
): DecoderStockView {
  return {
    decoder: {
      id: `trn:decoder:esu:${code}`,
      manufacturer: 'ESU',
      product_code: code,
      decoder_type: 'PLAIN',
      protocol: 'DCC',
      decoder_interface
    },
    available,
    installed,
    total: available + installed
  };
}

/** Three decoders for €25.00 each */
export function makePurchase(code: string): DecoderPurchaseView {
  return {
    id: `trn:decoder-purchase:${code}`,
    decoder: makeStock(code, 0).decoder,
    quantity: 3,
    unitPrice: { amount: 2500, currency: 'EUR' },
    total: { amount: 7500, currency: 'EUR' },
    sellerId: 'trn:seller:shop',
    sellerName: 'Train Shop',
    purchaseDate: '2026-03-01'
  };
}
