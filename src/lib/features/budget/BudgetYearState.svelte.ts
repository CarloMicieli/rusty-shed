import type { AddExtraBudgetArgs, SetBudgetConfigArgs } from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/BudgetService';
import type { BudgetYear } from './utils/budget-year';

/**
 * The budget and spending of the year on screen.
 *
 * Nothing is cached: a purchase or a new budget changes every month after it.
 */
export class BudgetYearState {
  #year = $state(0);
  #spendingYears = $state.raw<number[]>([]);
  #data = $state.raw<BudgetYear | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;

  constructor(year: number) {
    this.#year = year;
  }

  get year(): number {
    return this.#year;
  }

  /** The years with purchases, known since the first load */
  get spendingYears(): number[] {
    return this.#spendingYears;
  }

  /** Null until the selected year has loaded */
  get data(): BudgetYear | null {
    return this.#data;
  }

  /** Why the last load of the selected year failed */
  get error(): NormalizedError | null {
    return this.#error;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  async load(year: number = this.#year): Promise<void> {
    const request = ++this.#request;
    if (year !== this.#year) {
      this.#year = year;
      this.#data = null;
      this.#error = null;
    }
    this.#isLoading = true;
    const result = await logged('[Budget] Failed to load', service.getBudgetYear(year));
    // Another year or a newer answer may have been asked for in the meantime
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (!result.ok) return;
    this.#data = result.data;
    this.#spendingYears = result.data.spendingYears;
  }

  // The changes below load the year again once they are saved

  /** The budget takes the currency from the settings, as the purchases do */
  saveBudget(budget: Omit<SetBudgetConfigArgs, 'currency'>): Promise<SafeResult<unknown>> {
    return this.#thenLoad('save the budget', service.setBudget(budget));
  }

  /** Adds money to a month of the selected year */
  addExtra(extra: Omit<AddExtraBudgetArgs, 'currency' | 'year'>): Promise<SafeResult<unknown>> {
    return this.#thenLoad(
      'add the extra budget',
      // Only extras in the currency of the budget add to it
      service.addExtraBudget({ ...extra, year: this.#year, currency: this.#data?.currency })
    );
  }

  removeExtra(id: string): Promise<SafeResult<unknown>> {
    return this.#thenLoad('remove the extra budget', service.removeExtraBudget(id));
  }

  async #thenLoad<T>(what: string, change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged(`[Budget] Failed to ${what}`, change);
    if (result.ok) await this.load();
    return result;
  }
}
