import type {
  CatalogueLookupError,
  CatalogueModelView_Serialize,
  CatalogueRollingStockView_Serialize,
  Language,
  PrototypeSelection_Deserialize,
  RollingStockInput_Deserialize
} from '#lib/bindings.ts';
import type {
  AddModelFormState,
  RollingStockFormEntry
} from '#lib/features/collecting/types/AddModelFormTypes.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import * as m from '#lib/paraglide/messages.js';
import type { CatalogueExtras, CatalogueModel } from '#lib/utils/catalogue-extras.ts';
import { rollingStockEntrySchema } from '../schemas/collection-form';

/** Maps a model of the catalogue to the form fields it fills in, which leave out the purchase. */
export function toFormFields(
  model: CatalogueModelView_Serialize
): Omit<AddModelFormState, 'purchase' | 'catalogue'> & { catalogue: CatalogueExtras } {
  return {
    manufacturerId: model.manufacturerId,
    productCode: model.productCode,
    description: model.description,
    category: model.category,
    scale: model.scale,
    powerMethod: model.powerMethod,
    epoch: model.epoch,
    rollingStocks: model.rollingStocks.map(toEntry),
    catalogue: {
      manufacturerId: model.manufacturerId,
      productCode: model.productCode,
      description: model.description,
      descriptions: model.descriptions,
      details: model.details,
      deliveryDate: model.deliveryDate,
      availabilityStatus: model.availabilityStatus
    }
  };
}

/** The fields of the form replace the details that they show */
function toEntry(rollingStock: CatalogueRollingStockView_Serialize): RollingStockFormEntry {
  const { prototype, livery, details } = rollingStock;
  return {
    uid: crypto.randomUUID(),
    prototypeId: prototype?.id ?? null,
    // Without a class there is nothing to create: the user has to choose the prototype
    newPrototype:
      prototype || !rollingStock.seriesCode
        ? null
        : {
            railwayCompanyId: rollingStock.railwayCompanyId,
            seriesCode: rollingStock.seriesCode,
            series: details.series
          },
    category: prototype?.category ?? rollingStock.category,
    liveryId: livery?.id ?? null,
    newLivery: livery ? null : details.livery,
    type: ownValue(rollingStock.subcategory, prototype?.rollingStockType),
    serviceLevel: ownValue(details.serviceLevel, prototype?.serviceLevel),
    friendlyName: ownValue(details.friendlyName, prototype?.friendlyName),
    roadNumber: rollingStock.roadNumber ?? '',
    details: { ...details, livery: null, series: null, serviceLevel: null, friendlyName: null }
  };
}

/** Empty when the vehicle is like its prototype */
function ownValue<T extends string>(value: T | null, inherited: string | null | undefined): T | '' {
  return value === null || value === inherited ? '' : value;
}

export function emptyRollingStock(): RollingStockFormEntry {
  return {
    uid: crypto.randomUUID(),
    prototypeId: null,
    newPrototype: null,
    category: null,
    liveryId: null,
    newLivery: null,
    type: '',
    serviceLevel: '',
    friendlyName: '',
    roadNumber: '',
    details: null
  };
}

/** What is saved of a valid entry */
export function toRollingStockInput(entry: RollingStockFormEntry): RollingStockInput_Deserialize {
  const language = getLocale();
  return {
    // The rest is all the catalogue knows, which the form shows without editing it
    isDummy: entry.details?.isDummy,
    depot: entry.details?.depot,
    control: entry.details?.control,
    dccInterface: entry.details?.dccInterface,
    lengthOverBuffers: entry.details?.lengthOverBuffers,
    technicalSpecifications: entry.details?.technicalSpecifications,
    prototype: toPrototypeSelection(entry, language),
    livery: entry.liveryId
      ? { kind: 'existing', id: entry.liveryId }
      : entry.newLivery
        ? { kind: 'described', name: entry.newLivery, language }
        : null,
    rollingStockType: entry.type || null,
    serviceLevel: entry.serviceLevel || null,
    friendlyName: entry.friendlyName.trim() || null,
    roadNumber: entry.roadNumber || null
  };
}

function toPrototypeSelection(
  { prototypeId, newPrototype, category }: RollingStockFormEntry,
  language: Language
): PrototypeSelection_Deserialize {
  if (prototypeId) return { kind: 'existing', id: prototypeId };
  if (!newPrototype || !category) throw new Error('The entry has no prototype');
  return { kind: 'described', ...newPrototype, category, language };
}

/** What is saved of a model for the forms that don't show its vehicles: only the complete ones */
export function toCatalogueModel(model: CatalogueModelView_Serialize): CatalogueModel {
  const { rollingStocks, catalogue } = toFormFields(model);
  const complete = rollingStocks.filter(
    (entry) => rollingStockEntrySchema.safeParse(entry).success
  );
  return {
    ...catalogue,
    rollingStocks: complete.map(toRollingStockInput),
    incompleteCount: rollingStocks.length - complete.length
  };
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
