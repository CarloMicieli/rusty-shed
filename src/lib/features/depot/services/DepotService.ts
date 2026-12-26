import { commands, type DepotView } from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Every vehicle the user has at home, with its texts in the language of the app */
export function getDepot(): Promise<SafeResult<DepotView>> {
  return safeCmd(() => commands.getDepot(getLocale()));
}
