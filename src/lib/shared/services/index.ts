/**
 * Shared Services - Public API
 *
 * This module exports all shared services.
 */

// Infrastructure Services
export { safeCmd } from './safe-cmd';
export { logged } from './logged';
export {
  safeInvoke,
  invokeOrThrow,
  safeInvokeWithRetry,
  normalizeError,
  isConflict
} from './TauriAdapter';
export {
  LocaleService,
  setLocaleService,
  getLocaleService,
  setActiveLocale
} from './LocaleService.svelte';
export { AppService, setAppService, getAppService } from './AppService.svelte';
