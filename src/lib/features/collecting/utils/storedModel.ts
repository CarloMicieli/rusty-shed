import type { RailwayModelView_Serialize, StoredModelView_Serialize } from '#lib/bindings.ts';
import type { CatalogueModel } from '#lib/utils/catalogue-extras.ts';

/** The fields of the forms that a stored model fills in */
export type StoredModelDetails = Pick<
  RailwayModelView_Serialize,
  'description' | 'category' | 'scale' | 'powerMethod' | 'epoch'
>;

export function storedModelDetails({ model }: StoredModelView_Serialize): StoredModelDetails {
  const { description, category, scale, powerMethod, epoch } = model;
  return { description, category, scale, powerMethod, epoch };
}

/**
 * What a form keeps of a stored model, in place of what the catalogue says. Nothing in it changes
 * the model when the form is saved: its text stays in the language it is stored in.
 */
export function toStoredCatalogue(
  args: { manufacturerId: string; productCode: string },
  { model, copies }: StoredModelView_Serialize
): CatalogueModel {
  return {
    ...args,
    description: model.description,
    descriptions: {
      en: null,
      it: null,
      de: null,
      fr: null,
      [model.descriptionLang]: model.description
    },
    details: { en: null, it: null, de: null, fr: null },
    deliveryDate: null,
    availabilityStatus: null,
    rollingStocks: [],
    incompleteCount: 0,
    stored: {
      copies,
      vehicleCount: model.rollingStock.length,
      lacksDescription: !model.description
    }
  };
}
