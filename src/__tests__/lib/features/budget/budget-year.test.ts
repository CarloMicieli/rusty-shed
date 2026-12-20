import { describe, expect, it } from 'vitest';
import {
  monthNames,
  share,
  spentInYear,
  toBudgetYear,
  yearTotal
} from '$lib/features/budget/utils/budget-year';
import { makeBootstrap, makeConfig, makeRecord } from './fixtures';

describe('budget-year', () => {
  it('adds the extras to the year, but not what moves between its months', () => {
    const records = [
      makeRecord({ month: 1, actualSpend: 4000, rolloverOut: 6000, remaining: 6000 }),
      makeRecord({
        month: 2,
        extraBudget: 5000,
        rolloverIn: 6000,
        available: 21000,
        actualSpend: 1000,
        remaining: 20000
      })
    ];
    const year = toBudgetYear(2026, makeBootstrap(makeConfig(), records), []);
    expect(yearTotal(year)).toEqual({ spent: 5000, budget: 125000, remaining: 120000 });
    expect(year.months[1].budget).toEqual({
      available: 21000,
      remaining: 20000,
      extra: 5000,
      carriedOver: 6000
    });
  });

  it('keeps the spending when there is no budget', () => {
    const year = toBudgetYear(2026, makeBootstrap(null, [], [100, 250]), []);
    expect(yearTotal(year)).toBeNull();
    expect(spentInYear(year)).toBe(350);
    expect(year.months.every(({ budget }) => budget === null)).toBe(true);
  });

  it('keeps the bars between empty and full', () => {
    expect(share(50, 200)).toBe(25);
    expect(share(300, 200)).toBe(100);
    expect(share(0, 0)).toBe(0);
    expect(share(10, 0)).toBe(100);
  });

  it('names the months in the language of the app', () => {
    expect(monthNames('en-US')[0]).toBe('January');
    expect(monthNames('it-IT')[11]).toBe('Dicembre');
  });
});
