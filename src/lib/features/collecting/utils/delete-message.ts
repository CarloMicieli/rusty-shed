import * as m from '#lib/paraglide/messages.js';
import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
import { toaster } from '#lib/toaster.ts';

/** Tells how the deletion of a model ended */
export function showDeleteResult(result: SafeResult<unknown>): void {
  if (result.ok) {
    toaster.success(m.collection_delete_success());
  } else if (result.error.kind === 'not_found') {
    toaster.error(m.collection_delete_not_found());
  } else {
    const message = getErrorMessage(result.error);
    toaster.error(m.collection_delete_error_reason({ message }));
  }
}
