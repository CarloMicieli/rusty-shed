import type { FormationCategoryView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

/** The built-in categories to translate; EuroCity, Intercity and TEE are the same everywhere */
const BUILT_IN: Record<string, () => string> = {
  'trn:formation-category:express': m.formations_category_express,
  'trn:formation-category:regional': m.formations_category_regional,
  'trn:formation-category:freight': m.formations_category_freight,
  'trn:formation-category:special': m.formations_category_special,
  'trn:formation-category:thematic': m.formations_category_thematic
};

/** A category in the language of the app. The ones of the user keep the name they gave. */
export function categoryName(category: Pick<FormationCategoryView, 'id' | 'name'>): string {
  return BUILT_IN[category.id]?.() ?? category.name;
}
