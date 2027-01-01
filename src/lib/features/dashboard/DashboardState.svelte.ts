import { createContext } from 'svelte';
import type {
  BudgetDashboardSummary,
  MaintenanceCardView,
  OtherItemCounts
} from '#lib/bindings.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/DashboardService';

/**
 * What the home page shows besides the collection.
 *
 * The root layout keeps it: other pages also show the vehicles that need a service.
 */
export class DashboardState {
  #budget = $state.raw<BudgetDashboardSummary | null>(null);
  #otherItems = $state.raw<OtherItemCounts | null>(null);
  #dueMaintenance = $state.raw<MaintenanceCardView[]>([]);
  #dueMaintenanceFailed = $state(false);
  #budgetRequest = 0;
  #otherItemsRequest = 0;
  #maintenanceRequest = 0;

  /** Null until it is loaded for the first time */
  get budget(): BudgetDashboardSummary | null {
    return this.#budget;
  }

  /** What there is besides models. Null until it is loaded for the first time */
  get otherItems(): OtherItemCounts | null {
    return this.#otherItems;
  }

  get dueMaintenance(): MaintenanceCardView[] {
    return this.#dueMaintenance;
  }

  /** Whether the last load failed, and the list may be out of date */
  get dueMaintenanceFailed(): boolean {
    return this.#dueMaintenanceFailed;
  }

  /** The budget changes with every purchase. When it can't be loaded, the last one stays. */
  async loadBudget(): Promise<void> {
    const request = ++this.#budgetRequest;
    const result = await logged(
      '[Dashboard] Failed to load the budget',
      service.getBudgetSummary()
    );
    if (request === this.#budgetRequest && result.ok) this.#budget = result.data;
  }

  /** When the items can't be counted, the last counts stay. */
  async loadOtherItems(): Promise<void> {
    const request = ++this.#otherItemsRequest;
    const result = await logged(
      '[Dashboard] Failed to count the publications, track and scenery kits',
      service.getOtherItemCounts()
    );
    if (request === this.#otherItemsRequest && result.ok) this.#otherItems = result.data;
  }

  async loadDueMaintenance(): Promise<void> {
    const request = ++this.#maintenanceRequest;
    const result = await logged(
      '[Dashboard] Failed to load the due services',
      service.getDueMaintenance()
    );
    if (request !== this.#maintenanceRequest) return;
    this.#dueMaintenanceFailed = !result.ok;
    if (result.ok) this.#dueMaintenance = result.data;
  }
}

export const [getDashboardContext, setDashboardContext] = createContext<DashboardState>();
