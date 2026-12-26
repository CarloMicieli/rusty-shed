import { commands, type GlobalSearchResultView } from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Finds models in the collection and the wishlists, with their texts in the language of the app */
export function globalSearch(query: string): Promise<SafeResult<GlobalSearchResultView[]>> {
  return safeCmd(() => commands.globalSearch({ query, lang: getLocale() }));
}
