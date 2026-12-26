import type { SceneryProductView, SceneryScale } from '#lib/bindings.ts';
import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
import * as m from '#lib/paraglide/messages.js';
import { SCALE_DISPLAY_MAP, scaleOptions } from '#lib/utils/enum-options.ts';

export function sceneryTitle(product: SceneryProductView): string {
  return product.description || `${product.manufacturerName} ${product.productCode}`;
}

export function sceneryScaleLabel(scale: SceneryScale): string {
  return scale === 'NEUTRAL' ? m.scenery_scale_neutral() : SCALE_DISPLAY_MAP[scale];
}

/** Neutral comes first, being the choice no other product has */
export function sceneryScaleOptions(): { value: SceneryScale; label: string }[] {
  return [{ value: 'NEUTRAL', label: m.scenery_scale_neutral() }, ...scaleOptions()];
}

/** Length, width and height, with a dash for what is unknown; null when nothing is known */
export function sceneryDimensions(product: SceneryProductView): string | null {
  const sizes = [product.lengthMm, product.widthMm, product.heightMm];
  if (sizes.every((size) => size == null)) return null;
  return sizes.map((size) => (size == null ? '—' : regionalManager.formatLength(size))).join(' × ');
}
