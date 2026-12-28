import { setContext, getContext } from 'svelte';
import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/MaintenanceService';
import type {
  MaintenanceCardView,
  AddMaintenanceArgs,
  MaintenanceCardEventView
} from '#lib/bindings.ts';

const STATE_KEY = Symbol('maintenance-detail-state');

/** One maintenance card with its services, for its page */
export default class MaintenanceDetailState {
  #card = $state.raw<MaintenanceCardView | null>(null);
  #isLoading = $state(false);
  #error = $state<string | null>(null);
  #latestLoad: Promise<void> = Promise.resolve();
  #request = 0;

  get card(): MaintenanceCardView | null {
    return this.#card;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get error(): string | null {
    return this.#error;
  }

  loadCard(id: string): Promise<void> {
    this.#latestLoad = this.#load(id, ++this.#request);
    return this.#latestLoad;
  }

  async #load(id: string, request: number): Promise<void> {
    this.#isLoading = true;
    this.#error = null;
    const result = await logged('[Maintenance] Failed to load a card', service.getCard(id));
    // Whoever waits for this load looks for the card next, and leaves the page when there is none
    if (request !== this.#request) return this.#latestLoad;

    this.#isLoading = false;
    if (result.ok) this.#card = result.data;
    else this.#error = getErrorMessage(result.error);
  }

  async deleteEvent(eventId: string): Promise<SafeResult<null>> {
    if (!this.#card) return { ok: true, data: null };

    const cardId = this.#card.id;
    const result = await service.deleteEvent(eventId);
    if (result.ok) await this.loadCard(cardId);
    return result;
  }

  async addEvent(args: AddMaintenanceArgs): Promise<SafeResult<null>> {
    if (!this.#card) return { ok: true, data: null };

    // Optimistically prepend the new event before awaiting the backend
    const optimisticId = crypto.randomUUID();
    const optimisticEvent: MaintenanceCardEventView = {
      id: optimisticId,
      datePerformed: args.datePerformed,
      maintenanceType: null,
      notes: args.notes
    };
    this.#card = {
      ...this.#card,
      events: [optimisticEvent, ...this.#card.events]
    };

    const result = await service.addEvent(args);
    if (!result.ok) {
      // Rollback optimistic update
      if (this.#card) {
        this.#card = {
          ...this.#card,
          events: this.#card.events.filter((e) => e.id !== optimisticId)
        };
      }
      return result;
    }

    // Reload card to get the server-updated state (next_maintenance_date etc.)
    await this.loadCard(this.#card?.id ?? args.maintenanceCardId);
    return result;
  }
}

export function setMaintenanceDetailState(state: MaintenanceDetailState): void {
  setContext(STATE_KEY, state);
}

export function getMaintenanceDetailState(): MaintenanceDetailState {
  const state = getContext<MaintenanceDetailState>(STATE_KEY);
  if (!state) {
    throw new Error(
      'MaintenanceDetailState not found in context. Did you forget to call setMaintenanceDetailState?'
    );
  }
  return state;
}
