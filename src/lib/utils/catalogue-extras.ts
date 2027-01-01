import type {
  AvailabilityStatus,
  LocalizedText_Serialize,
  ModelCopy,
  RollingStockInput_Deserialize,
  SimplifiedRailwayModelArgs_Deserialize
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import { isDescriptionTooLong, LANGUAGES, localizedText } from './localized-text.ts';

/**
 * What the catalogue says about a model beyond the fields of the form.
 * It only applies to the manufacturer and product code it was retrieved for.
 */
export interface CatalogueExtras {
  manufacturerId: string;
  productCode: string;
  /** The text the form was filled in with */
  description: string;
  /** The same text in every language the catalogue has it in */
  descriptions: LocalizedText_Serialize;
  details: LocalizedText_Serialize;
  deliveryDate: string | null;
  availabilityStatus: AvailabilityStatus | null;
  /** Set when the model is stored already: then the form only shows what is stored */
  stored?: StoredModel;
}

export interface StoredModel {
  /** Those in the collection, neither sold nor removed */
  copies: ModelCopy[];
  vehicleCount: number;
  /** A model without one can't be saved by the forms, so they ask for it */
  lacksDescription: boolean;
}

/** For the forms that save the vehicles of the catalogue without showing them */
export interface CatalogueModel extends CatalogueExtras {
  rollingStocks: RollingStockInput_Deserialize[];
  /** The vehicles left out, as the user would have to complete them */
  incompleteCount: number;
}

interface FormWithCatalogue<T extends CatalogueExtras> {
  manufacturerId: string | null;
  productCode: string;
  description: string;
  catalogue: T | null;
}

/** Returns what the catalogue says of the model in the form, unless it is of another model. */
export function catalogueExtrasFor<T extends CatalogueExtras>(
  form: Pick<FormWithCatalogue<T>, 'manufacturerId' | 'productCode' | 'catalogue'>
): T | null {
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
export function descriptionTexts(
  form: FormWithCatalogue<CatalogueExtras>
): LocalizedText_Serialize {
  const catalogue = catalogueExtrasFor(form);
  const text = form.description.trim();
  const texts = localizedText(catalogue?.descriptions);
  for (const language of LANGUAGES) {
    if (isDescriptionTooLong(texts[language] ?? '')) texts[language] = null;
  }
  if (catalogue && text === catalogue.description.trim()) return texts;
  return { ...texts, [getLocale()]: text };
}

/** The parts of a new model that the catalogue can know, for a form that doesn't show them */
export function catalogueArgs(
  form: FormWithCatalogue<CatalogueModel>
): Pick<
  SimplifiedRailwayModelArgs_Deserialize,
  'description' | 'details' | 'deliveryDate' | 'availabilityStatus' | 'rollingStocks'
> {
  const catalogue = catalogueExtrasFor(form);
  return {
    description: descriptionTexts(form),
    details: catalogue?.details,
    deliveryDate: catalogue?.deliveryDate ?? null,
    availabilityStatus: catalogue?.availabilityStatus ?? null,
    rollingStocks: catalogue?.rollingStocks ?? []
  };
}
