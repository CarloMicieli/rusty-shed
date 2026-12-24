import type { DepotView } from '$lib/bindings';
import { getLocale } from '$lib/paraglide/runtime.js';
import { safeInvoke, type SafeResult } from '$lib/services';

/** Every vehicle the user has at home, with its texts in the language of the app */
export function getDepot(): Promise<SafeResult<DepotView>> {
  return safeInvoke<DepotView>('get_depot', { lang: getLocale() });
}
