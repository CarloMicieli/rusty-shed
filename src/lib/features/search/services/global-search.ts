import { commands, type GlobalSearchResultView, type Language } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Finds models in the collection and the wishlists, with their texts in the given language */
export function globalSearch(
  query: string,
  lang: Language
): Promise<SafeResult<GlobalSearchResultView[]>> {
  return safeCmd(() => commands.globalSearch({ query, lang }));
}
