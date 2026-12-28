import { setContext, getContext } from 'svelte';
import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/MaintenanceService';
import type {
  MaintenanceCardView,
  MaintenanceCardId,
  OwnedRollingStockId,
  AddMaintenanceArgs
} from '#lib/bindings.ts';

// ─────────────────────────────────────────────────────────────
// CONTEXT KEY (for Dependency Injection)
// ─────────────────────────────────────────────────────────────
const STATE_KEY = Symbol('maintenance-state');

/**
 * Every maintenance card.
 *
 * A change loads them again once it is saved, and returns its result for the component to show.
 */
export default class MaintenanceState {
  // Private reactive state
  #cards = $state.raw<MaintenanceCardView[]>([]);
  #isLoading = $state(false);
  #error = $state<string | null>(null);
  #request = 0;

  // Public readonly getters
  get cards(): MaintenanceCardView[] {
    return this.#cards;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get error(): string | null {
    return this.#error;
  }

  get hasCards(): boolean {
    return this.#cards.length > 0;
  }

  // ─────────────────────────────────────────────────────────────
  // PUBLIC METHODS
  // ─────────────────────────────────────────────────────────────

  /**
   * Load every maintenance card, whether due or not.
   */
  async loadCards(): Promise<void> {
    const request = ++this.#request;
    this.#error = null;

    // In a local-first Tauri app, DB reads are often < 10ms.
    // Defer the loading spinner to avoid flashing it for fast responses.
    const loadingTimeout = setTimeout(() => {
      if (request === this.#request) this.#isLoading = true;
    }, 100);

    const result = await logged('[Maintenance] Failed to load the cards', service.getCards());
    clearTimeout(loadingTimeout);
    if (request !== this.#request) return;

    this.#isLoading = false;
    if (result.ok) {
      this.#cards = result.data;
    } else {
      this.#error = getErrorMessage(result.error);
    }
  }

  /** Creates the maintenance card of a vehicle */
  createMaintenanceCard(
    ownedRollingStockId: OwnedRollingStockId
  ): Promise<SafeResult<MaintenanceCardId>> {
    return this.#thenLoad(service.createCard(ownedRollingStockId));
  }

  /** Adds a service to a card, which updates its due date */
  addMaintenanceEvent(args: AddMaintenanceArgs): Promise<SafeResult<null>> {
    return this.#thenLoad(service.addEvent(args));
  }

  async #thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged('[Maintenance] Failed to save a change', change);
    if (result.ok) await this.loadCards();
    return result;
  }

  /**
   * Retry loading the cards after an error.
   */
  async retry(): Promise<void> {
    await this.loadCards();
  }
}

// ─────────────────────────────────────────────────────────────
// CONTEXT HELPERS
// ─────────────────────────────────────────────────────────────

/**
 * Set the MaintenanceState in the Svelte context.
 */
export function setMaintenanceState(state: MaintenanceState): void {
  setContext(STATE_KEY, state);
}

/**
 * Get the MaintenanceState from the Svelte context.
 */
export function getMaintenanceState(): MaintenanceState {
  const state = getContext<MaintenanceState>(STATE_KEY);
  if (!state) {
    throw new Error(
      'MaintenanceState not found in context. Did you forget to call setMaintenanceState?'
    );
  }
  return state;
}
