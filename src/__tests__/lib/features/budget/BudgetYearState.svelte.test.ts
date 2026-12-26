import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { BudgetYearState } from '#lib/features/budget/BudgetYearState.svelte.ts';
import { makeBootstrap, makeConfig, makeRecord } from './fixtures';

const refusal = { DatabaseError: { message: 'locked', error_id: 'e-1' } };

/** What each command answers; a function may also fail or wait */
let answers: Record<string, (args: { args: { year: number } }) => unknown>;
const called = () => invoke.mock.calls.map(([command]) => command as string);

describe('BudgetYearState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    answers = {
      get_budget_bootstrap: ({ args: { year } }) =>
        makeBootstrap(makeConfig(), [makeRecord({ year, month: 1 })]),
      get_extra_budgets: () => []
    };
    invoke.mockImplementation(async (command: string, args) => answers[command]?.(args) ?? null);
  });

  it('has nothing until the year is loaded', async () => {
    const budget = new BudgetYearState(2026);
    const loading = budget.load();
    expect(budget.isLoading).toBe(true);
    expect(budget.data).toBeNull();
    await loading;
    expect(budget.isLoading).toBe(false);
    expect(budget.data?.year).toBe(2026);
  });

  it('keeps the year when loading it again fails, until a load succeeds', async () => {
    const budget = new BudgetYearState(2026);
    await budget.load();
    answers.get_extra_budgets = () => Promise.reject(refusal);
    await budget.load();
    expect(budget.error?.kind).toBe('database');
    expect(budget.data?.year).toBe(2026);

    answers.get_extra_budgets = () => [];
    const again = budget.load();
    expect(budget.error).not.toBeNull();
    await again;
    expect(budget.error).toBeNull();
  });

  it('shows neither the numbers nor the failure of another year', async () => {
    const budget = new BudgetYearState(2026);
    await budget.load();
    answers.get_extra_budgets = () => Promise.reject(refusal);
    await budget.load();

    answers.get_extra_budgets = () => [];
    const loading = budget.load(2025);
    expect(budget.year).toBe(2025);
    expect(budget.data).toBeNull();
    expect(budget.error).toBeNull();
    await loading;
    expect(budget.data?.year).toBe(2025);
  });

  it('ignores the answer for a year that is no longer selected', async () => {
    let answerOld = (_extras: unknown) => {};
    answers.get_extra_budgets = () => new Promise((resolve) => (answerOld = resolve));
    const budget = new BudgetYearState(2026);
    const older = budget.load();
    answers.get_extra_budgets = () => [];
    await budget.load(2025);

    answerOld([]);
    await older;
    expect(budget.data?.year).toBe(2025);
  });

  it.each([
    [
      'set_budget_config',
      (budget: BudgetYearState) => budget.saveBudget({ mode: 'MONTHLY', baseAmount: 100 })
    ],
    [
      'add_extra_budget',
      (budget: BudgetYearState) => budget.addExtra({ month: 1, amount: 100, reason: null })
    ],
    ['remove_extra_budget', (budget: BudgetYearState) => budget.removeExtra('extra-1')]
  ])('loads again after %s, and returns its failure', async (command, change) => {
    const budget = new BudgetYearState(2026);
    expect((await change(budget)).ok).toBe(true);
    expect(called()).toEqual([command, 'get_budget_bootstrap', 'get_extra_budgets']);

    invoke.mockClear();
    answers[command] = () => Promise.reject(refusal);
    expect(await change(budget)).toMatchObject({ ok: false, error: { kind: 'database' } });
    expect(called()).toEqual([command]);
    // Only a failed load goes in place of the numbers
    expect(budget.error).toBeNull();
  });
});
