import {
  commands,
  type AddExtraBudgetArgs_Deserialize,
  type SetBudgetConfigArgs_Deserialize
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
import { toaster } from '#lib/toaster.ts';
import { toBudgetYear, type BudgetYear } from './utils/budget-year';

/**
 * The budget and spending of the year on screen.
 *
 * Nothing is cached: a purchase or a new budget changes every month after it.
 */
export class BudgetYearState {
  #year = $state(0);
  #data = $state.raw<BudgetYear | null>(null);
  #error = $state<string | null>(null);
  #request = 0;

  constructor(year: number) {
    this.#year = year;
  }

  get year(): number {
    return this.#year;
  }

  /** Null until the selected year has loaded */
  get data(): BudgetYear | null {
    return this.#data;
  }

  get error(): string | null {
    return this.#error;
  }

  async load(year: number = this.#year): Promise<void> {
    const request = ++this.#request;
    if (year !== this.#year) this.#data = null;
    this.#year = year;
    this.#error = null;
    try {
      const [bootstrap, extras] = await Promise.all([
        commands.getBudgetBootstrap({ year }),
        commands.getExtraBudgets({ year })
      ]);
      // Another year or a newer answer may have been asked for in the meantime
      if (request === this.#request) this.#data = toBudgetYear(year, bootstrap, extras);
    } catch (err) {
      console.error('[Finance] Failed to load:', err);
      if (request === this.#request) this.#error = getErrorMessage(normalizeError(err));
    }
  }

  /** The budget takes the currency from the settings, as the purchases do */
  saveBudget(args: Omit<SetBudgetConfigArgs_Deserialize, 'currency'>): Promise<boolean> {
    return this.#change(() => commands.setBudgetConfig(args), m.budget_config_saved());
  }

  addExtra(args: Omit<AddExtraBudgetArgs_Deserialize, 'currency'>): Promise<boolean> {
    // Only extras in the currency of the budget add to it
    const currency = this.#data?.currency;
    return this.#change(
      () => commands.addExtraBudget({ ...args, currency }),
      m.budget_extra_saved_toast()
    );
  }

  removeExtra(id: string): Promise<boolean> {
    return this.#change(() => commands.removeExtraBudget({ id }), m.budget_extra_removed());
  }

  /** Resolves to whether the change was saved */
  async #change(run: () => Promise<unknown>, success: string): Promise<boolean> {
    try {
      await run();
    } catch (err) {
      console.error('[Finance] Failed to save:', err);
      toaster.error({ title: getErrorMessage(normalizeError(err)) });
      return false;
    }
    toaster.success({ title: success });
    await this.load();
    return true;
  }
}
