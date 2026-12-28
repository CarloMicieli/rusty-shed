import type { FormationUsageView } from '#lib/bindings.ts';
import { getFormationUsages } from '#lib/services/formation-usage.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';

/** The train formations that the owned vehicles are in, for whoever shows or changes a vehicle */
export class FormationUsageState {
  #usages = $state.raw<FormationUsageView[] | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;

  #byVehicle = $derived(
    Map.groupBy(this.#usages ?? [], ({ owned_rolling_stock_id }) => owned_rolling_stock_id)
  );

  /** False until the first successful load, when no formations doesn't mean a free vehicle */
  get hasLoaded(): boolean {
    return this.#usages !== null;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  /** Each formation once, by name */
  formationsOf(vehicleId: string): FormationUsageView[] {
    return this.#byVehicle.get(vehicleId) ?? [];
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    const result = await logged('[Formations] Failed to load the usages', getFormationUsages());
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (result.ok) this.#usages = result.data;
  }
}
