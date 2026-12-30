import * as m from '#lib/paraglide/messages.js';
import { getErrorMessage, isRetryableError, type SafeResult } from '#lib/shared/domain/index.ts';
import { toaster } from '#lib/toaster.ts';

/**
 * Runs a change that has no form of its own, and tells how it goes. A failure offers to repeat the
 * change when that can help.
 */
export async function announceChange<T>(
  change: () => Promise<SafeResult<T>>
): Promise<SafeResult<T>> {
  // It stays until the outcome takes its place
  const id = toaster.loading(m.collection_toast_loading(), {
    duration: Number.POSITIVE_INFINITY
  });
  const result = await change();
  if (result.ok) {
    toaster.success(m.collection_toast_success(), { id, duration: 2000 });
  } else {
    toaster.error(getErrorMessage(result.error) || m.collection_toast_error(), {
      id,
      duration: 5000,
      action: isRetryableError(result.error)
        ? { label: m.collection_toast_retry(), onClick: () => void announceChange(change) }
        : undefined
    });
  }
  return result;
}
