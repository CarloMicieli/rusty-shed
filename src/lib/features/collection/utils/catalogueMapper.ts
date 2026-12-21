import type { CatalogueLookupError, CatalogueModelView_Serialize } from '$lib/bindings';
import type {
  AddModelFormState,
  CatalogueExtras
} from '$lib/features/collection/types/AddModelFormTypes';
import * as m from '$lib/paraglide/messages.js';

/** Maps a model of the catalogue to the form fields it fills in, which leave out the purchase. */
export function toFormFields(
  model: CatalogueModelView_Serialize
): Omit<AddModelFormState, 'purchase'> {
  return {
    manufacturerId: model.manufacturerId,
    productCode: model.productCode,
    description: model.description,
    category: model.category,
    scale: model.scale,
    powerMethod: model.powerMethod,
    epoch: model.epoch,
    rollingStocks: model.rollingStocks.map((rollingStock) => ({
      uid: crypto.randomUUID(),
      railwayCompanyId: rollingStock.railwayCompanyId,
      seriesCode: rollingStock.seriesCode,
      roadNumber: rollingStock.roadNumber ?? '',
      category: rollingStock.category,
      subcategory: rollingStock.subcategory,
      details: rollingStock.details
    })),
    catalogue: {
      manufacturerId: model.manufacturerId,
      productCode: model.productCode,
      details: model.details,
      deliveryDate: model.deliveryDate,
      availabilityStatus: model.availabilityStatus
    }
  };
}

/** Returns what the catalogue says of the model in the form, unless it is of another model. */
export function catalogueExtrasFor(form: AddModelFormState): CatalogueExtras | null {
  const { catalogue } = form;
  return catalogue?.manufacturerId === form.manufacturerId &&
    catalogue?.productCode === form.productCode.trim()
    ? catalogue
    : null;
}

function isLookupError(error: unknown): error is CatalogueLookupError {
  return typeof error === 'object' && error !== null && 'kind' in error;
}

export function lookupErrorMessage(error: unknown): string {
  if (!isLookupError(error)) return m.catalogue_lookup_error_internal();

  switch (error.kind) {
    case 'invalidInput':
      return m.catalogue_lookup_error_invalid_input();
    case 'notFound':
      return m.catalogue_lookup_error_not_found();
    case 'unreachable':
      return m.catalogue_lookup_error_unreachable();
    case 'invalidResponse':
      return m.catalogue_lookup_error_invalid_response();
    case 'unknownRailwayCompany':
      return m.catalogue_lookup_error_unknown_company({ name: error.name });
    default:
      return m.catalogue_lookup_error_internal();
  }
}
