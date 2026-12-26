import type {
  CatalogueLookupError,
  CatalogueModelView_Serialize,
  CatalogueRollingStockView_Serialize,
  Language,
  LocalizedText_Serialize,
  PrototypeSelection_Deserialize,
  RollingStockInput_Deserialize
} from '#lib/bindings.ts';
import type {
  AddModelFormState,
  CatalogueExtras,
  RollingStockFormEntry
} from '#lib/features/collecting/types/AddModelFormTypes.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import * as m from '#lib/paraglide/messages.js';
import { isDescriptionTooLong, LANGUAGES, localizedText } from '#lib/utils/localized-text.ts';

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

/** Returns what the catalogue says of the model in the form, unless it is of another model. */
export function catalogueExtrasFor(form: AddModelFormState): CatalogueExtras | null {
  const { catalogue } = form;
  return catalogue?.manufacturerId === form.manufacturerId &&
    catalogue?.productCode === form.productCode.trim()
    ? catalogue
    : null;
}

/**
 * The description in every language that is known. What the user typed is in the language in use;
 * a text of the catalogue left as it was stays in its own. The texts in the other languages are
 * left out when they are too long: they would have the model refused, and the form doesn't show them.
 */
export function descriptionTexts(form: AddModelFormState): LocalizedText_Serialize {
  const catalogue = catalogueExtrasFor(form);
  const text = form.description.trim();
  const texts = localizedText(catalogue?.descriptions);
  for (const language of LANGUAGES) {
    if (isDescriptionTooLong(texts[language] ?? '')) texts[language] = null;
  }
  if (catalogue && text === catalogue.description.trim()) return texts;
  return { ...texts, [getLocale()]: text };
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
