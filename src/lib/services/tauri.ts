/**
 * Compatibility exports for the canonical shared Tauri adapter.
 *
 * New code should import these functions from $lib/shared/services.
 */
export {
  normalizeError,
  safeInvoke,
  invokeOrThrow,
  safeInvokeWithRetry
} from '../shared/services/TauriAdapter';
