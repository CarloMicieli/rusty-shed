import { setContext, getContext } from 'svelte';

const KEY = Symbol('rolling-stock-edit');

/**
 * Nearest-provider contract:
 * A model-details subtree establishes one context, and nested components share
 * that context. The fallback exists only for isolated component tests; it must
 * not be used to hide missing provider wiring in production composition.
 */
class RollingStockEditContext {
  activeEditId = $state<string | null>(null);

  setActive(id: string) {
    this.activeEditId = id;
  }

  clearActive() {
    this.activeEditId = null;
  }
}

export function setEditContext(): RollingStockEditContext {
  const ctx = new RollingStockEditContext();
  setContext(KEY, ctx);
  return ctx;
}

/** Returns the nearest edit context, or an isolated fallback when used without a provider. */
export function getEditContext(): RollingStockEditContext {
  return getContext<RollingStockEditContext>(KEY) ?? new RollingStockEditContext();
}
