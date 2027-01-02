import type {
  CreateTrackProductArgs,
  Language,
  PowerMethod,
  Scale,
  TrackCode,
  TrackProductView,
  TrackType,
  UpdateTrackProductArgs
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { toMillimeters } from './track-items';

export interface TrackProductForm {
  /** Empty until one is chosen */
  manufacturerId: string;
  productCode: string;
  description: string;
  /** Only in the language of the form, as another one may be shown elsewhere */
  details: string;
  trackType: TrackType;
  trackCode: TrackCode;
  withRoadbed: boolean;
  /** In millimetres, like the radius */
  length: number | null;
  radius: number | null;
  /** Empty when it is not known, like the power method */
  scale: Scale | '';
  powerMethod: PowerMethod | '';
}

export type TrackProductErrors = Partial<Record<keyof TrackProductForm, string>>;

export function emptyTrackProduct(): TrackProductForm {
  return {
    manufacturerId: '',
    productCode: '',
    description: '',
    details: '',
    trackType: 'STRAIGHT',
    trackCode: 'CODE_83',
    withRoadbed: false,
    length: null,
    radius: null,
    scale: '',
    powerMethod: ''
  };
}

/** The details in a language, without those that are shown in place of a missing text */
const detailsIn = (product: TrackProductView, lang: Language): string =>
  product.details_language === lang ? (product.details ?? '') : '';

export function trackProductForm(product: TrackProductView, lang: Language): TrackProductForm {
  return {
    manufacturerId: product.manufacturer_id,
    productCode: product.product_code,
    description: product.description,
    details: detailsIn(product, lang),
    trackType: product.track_type,
    trackCode: product.track_code,
    withRoadbed: product.with_roadbed,
    length: toMillimeters(product.length),
    radius: toMillimeters(product.radius),
    scale: product.scale ?? '',
    powerMethod: product.power_method ?? ''
  };
}

const measureError = (millimetres: number | null): string | undefined =>
  millimetres === null || millimetres > 0 ? undefined : m.input_invalid_length();

export function trackProductErrors(form: TrackProductForm): TrackProductErrors {
  return {
    manufacturerId: form.manufacturerId ? undefined : m.track_product_validation_manufacturer(),
    productCode: form.productCode.trim() ? undefined : m.track_product_validation_code(),
    description: form.description.trim() ? undefined : m.track_product_validation_description(),
    length: measureError(form.length),
    radius: measureError(form.radius)
  };
}

/** What the form holds, as the commands to create and to change a product take it */
function commonArgs(form: TrackProductForm) {
  const measure = (millimetres: number | null) =>
    millimetres === null ? null : { Millimeters: String(millimetres) };
  return {
    manufacturerId: form.manufacturerId,
    productCode: form.productCode.trim(),
    trackType: form.trackType,
    trackCode: form.trackCode,
    withRoadbed: form.withRoadbed,
    length: measure(form.length),
    radius: measure(form.radius),
    scale: form.scale || null,
    powerMethod: form.powerMethod || null
  };
}

export function toTrackProductArgs(form: TrackProductForm, lang: Language): CreateTrackProductArgs {
  return {
    ...commonArgs(form),
    lang,
    description: form.description.trim(),
    details: form.details.trim() || null
  };
}

/**
 * The description is left out when it is still the one shown: it may be in another language, and
 * must not be saved as the text of this one. The details are left out when they didn't change, and
 * are empty to remove them.
 */
export function toUpdateTrackProductArgs(
  form: TrackProductForm,
  product: TrackProductView,
  lang: Language
): UpdateTrackProductArgs {
  const description = form.description.trim();
  const details = form.details.trim();
  return {
    ...commonArgs(form),
    trackId: product.track_id,
    lang,
    description: description === product.description.trim() ? null : description,
    details: details === detailsIn(product, lang).trim() ? null : details
  };
}
