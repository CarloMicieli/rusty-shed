import { browser } from '$app/environment';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type BudgetDashboardSummary } from '$lib/bindings';
import { normalizeError } from '$lib/shared/services/TauriAdapter';

class FinanceState {
  data = $state<BudgetDashboardSummary | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  hasFetched = $state(false);

  #inFlight: Promise<BudgetDashboardSummary | null> | null = null;
  /** A refresh was asked for while loading, so what is being read may be out of date */
  #stale = false;
  #listening: symbol | null = null;
  #unlisten: UnlistenFn | null = null;

  async ensureLoaded(): Promise<BudgetDashboardSummary | null> {
    return this.#load(false);
  }

  async refresh(): Promise<BudgetDashboardSummary | null> {
    return this.#load(true);
  }

  async startListening(): Promise<void> {
    if (!browser || this.#listening) return;

    // Tells this start apart from the ones after a stop
    const listening = Symbol();
    this.#listening = listening;

    try {
      const unlisten = await listen('finance-data-changed', () => {
        void this.refresh();
      });

      if (this.#listening === listening) {
        this.#unlisten = unlisten;
      } else {
        unlisten();
      }
    } catch {
      // Ignore listener setup errors outside Tauri runtime (tests/browser preview).
      if (this.#listening === listening) this.#listening = null;
    }
  }

  stopListening(): void {
    this.#listening = null;
    this.#unlisten?.();
    this.#unlisten = null;
  }

  async #load(forceRefresh: boolean): Promise<BudgetDashboardSummary | null> {
    if (!forceRefresh && this.hasFetched) {
      return this.data;
    }

    if (this.#inFlight) {
      this.#stale ||= forceRefresh;
      return this.#inFlight;
    }

    this.loading = true;
    this.error = null;

    this.#inFlight = this.#read();

    try {
      return await this.#inFlight;
    } finally {
      this.#inFlight = null;
    }
  }

  async #read(): Promise<BudgetDashboardSummary | null> {
    try {
      let summary: BudgetDashboardSummary;
      do {
        this.#stale = false;
        summary = await commands.getBudgetDashboard();
      } while (this.#stale);

      this.data = summary;
      this.hasFetched = true;
      return summary;
    } catch (error) {
      this.error = normalizeError(error).message;
      return null;
    } finally {
      this.loading = false;
    }
  }
}

export const financeState = new FinanceState();
