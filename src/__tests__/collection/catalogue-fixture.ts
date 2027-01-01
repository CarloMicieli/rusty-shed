import type {
  CatalogueModelView_Serialize,
  ModelCopy,
  RollingStockDetails_Serialize,
  StoredModelView_Serialize
} from '#lib/bindings.ts';

export const catalogueDetails: RollingStockDetails_Serialize = {
  friendlyName: null,
  livery: 'TEE',
  series: null,
  depot: 'Roma',
  serviceLevel: null,
  isDummy: false,
  lengthOverBuffers: { inches: null, millimeters: '315' },
  control: 'DCC_READY',
  dccInterface: 'PLUX_22',
  technicalSpecifications: {
    minimum_radius: '360',
    coupling: { socket: null, close_couplers: 'YES', digital_shunting: 'NOT_APPLICABLE' },
    flywheel_fitted: null,
    body_shell: null,
    chassis: 'METAL_DIE_CAST',
    interior_lights: 'NO',
    lights: null,
    sprung_buffers: null
  }
};

export const catalogueModel: CatalogueModelView_Serialize = {
  manufacturerId: 'trn:manufacturer:acme',
  productCode: '1680',
  description: 'Set di due elettromotrici',
  descriptions: {
    en: 'Set of two railcars',
    it: 'Set di due elettromotrici',
    de: null,
    fr: null
  },
  details: { en: null, it: 'Edizione limitata', de: null, fr: null },
  scale: 'H0',
  epoch: 'IV',
  category: 'TRAIN_SETS',
  powerMethod: 'DC',
  deliveryDate: '2019/05',
  availabilityStatus: 'DISCONTINUED',
  rollingStocks: [
    {
      railwayCompanyId: 'trn:railway-company:fs',
      seriesCode: 'ALe 601',
      roadNumber: null,
      category: 'ELECTRIC_MULTIPLE_UNIT',
      subcategory: 'POWER_CAR',
      details: catalogueDetails,
      prototype: null,
      livery: null
    }
  ]
};

/** The same model, once it is stored with its vehicle */
export function storedModel(
  copies: ModelCopy[],
  description = 'Set of two railcars'
): StoredModelView_Serialize {
  const { scale, epoch, category, powerMethod } = catalogueModel;
  return {
    model: {
      description,
      descriptionLang: 'it',
      scale,
      epoch,
      category,
      powerMethod,
      rollingStock: [{}]
    } as StoredModelView_Serialize['model'],
    copies
  };
}
