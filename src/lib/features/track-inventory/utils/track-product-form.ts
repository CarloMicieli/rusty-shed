import type { CreateTrackProductArgs, Language, TrackCode, TrackType } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export interface TrackProductForm {
  /** Empty until one is chosen */
  manufacturerId: string;
  productCode: string;
  description: string;
  trackType: TrackType;
  trackCode: TrackCode;
  withRoadbed: boolean;
  /** In millimetres, like the radius */
  length: number | null;
  radius: number | null;
}

export type TrackProductErrors = Partial<Record<keyof TrackProductForm, string>>;

export function emptyTrackProduct(): TrackProductForm {
  return {
    manufacturerId: '',
    productCode: '',
    description: '',
    trackType: 'STRAIGHT',
    trackCode: 'CODE_83',
    withRoadbed: false,
    length: null,
    radius: null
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

export function toTrackProductArgs(form: TrackProductForm, lang: Language): CreateTrackProductArgs {
  const measure = (millimetres: number | null) =>
    millimetres === null ? null : { Millimeters: String(millimetres) };
  return {
    lang,
    manufacturerId: form.manufacturerId,
    productCode: form.productCode.trim(),
    description: form.description.trim(),
    details: null,
    trackType: form.trackType,
    trackCode: form.trackCode,
    withRoadbed: form.withRoadbed,
    length: measure(form.length),
    radius: measure(form.radius)
  };
}
