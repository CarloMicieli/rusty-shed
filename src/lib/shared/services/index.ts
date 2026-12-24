/**
 * Shared Services - Public API
 *
 * This module exports all shared services.
 */

// Infrastructure Services
export { safeInvoke, invokeOrThrow, safeInvokeWithRetry, normalizeError } from './TauriAdapter';
export {
  LocaleService,
  setLocaleService,
  getLocaleService,
  setActiveLocale
} from './LocaleService.svelte';
export { AppService, setAppService, getAppService } from './AppService.svelte';
