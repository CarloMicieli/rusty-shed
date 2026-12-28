import { commands, type GlobalSearchPageView } from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/**
 * Finds models in the collection and the wishlists, with their texts in the language of the app
 * @param offset How many of the best results to skip
 */
export function globalSearch(query: string, offset = 0): Promise<SafeResult<GlobalSearchPageView>> {
  return safeCmd(() => commands.globalSearch({ query, lang: getLocale(), offset }));
}
