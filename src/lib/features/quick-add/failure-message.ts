import * as m from '#lib/paraglide/messages.js';
import type { NormalizedError } from '#lib/shared/domain/index.ts';

export const isNameRefused = ({ fields }: NormalizedError): boolean =>
  fields?.name === 'error_name_without_letters_or_digits';

/** Why something new was not saved. The entity is what it is, such as a seller. */
export function quickAddFailureMessage(error: NormalizedError, entity: string): string {
  if (isNameRefused(error)) return m.quick_add_name_symbols_only();
  // The id comes from the name: different names can clash, e.g. "My Shop" and "My-Shop"
  return error.kind === 'conflict'
    ? m.quick_add_name_conflict({ entity })
    : m.quick_add_save_failed();
}
