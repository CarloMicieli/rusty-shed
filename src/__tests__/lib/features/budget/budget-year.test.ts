import { describe, expect, it } from 'vitest';
import {
  accessoriesInYear,
  decodersInYear,
  monthNames,
  monthTotal,
  publicationsInYear,
  share,
  sparePartsInYear,
  spentInYear,
  toBudgetYear,
  yearChoices,
  yearTotal
} from '#lib/features/budget/utils/budget-year.ts';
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
    expect(yearTotal(year)).toEqual({
      spent: 5000,
      accessories: 0,
      decoders: 0,
      spareParts: 0,
      publications: 0,
      budget: 125000,
      remaining: 120000
    });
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

  it('knows how much of the spending went on accessories and decoders', () => {
    const records = [
      makeRecord({ month: 1, actualSpend: 4000, accessoriesSpend: 1500, decodersSpend: 700 }),
      makeRecord({ month: 2, actualSpend: 500, accessoriesSpend: 500 })
    ];
    const withBudget = toBudgetYear(2026, makeBootstrap(makeConfig(), records), []);
    expect(yearTotal(withBudget)).toMatchObject({
      spent: 4500,
      accessories: 2000,
      decoders: 700,
      remaining: 115500
    });

    const without = toBudgetYear(2026, makeBootstrap(null, [], [100, 250], [0, 50], [30, 20]), []);
    expect(without.months.map(({ accessories }) => accessories)).toEqual([0, 50]);
    expect(accessoriesInYear(without)).toBe(50);
    expect(without.months.slice(0, 2).map(({ decoders }) => decoders)).toEqual([30, 20]);
    expect(decodersInYear(without)).toBe(50);
  });

  it('knows how much of the spending went on spare parts', () => {
    const records = [
      makeRecord({ month: 1, actualSpend: 4000, sparePartsSpend: 1600 }),
      makeRecord({ month: 2, actualSpend: 800, sparePartsSpend: 800 })
    ];
    const withBudget = toBudgetYear(2026, makeBootstrap(makeConfig(), records), []);
    expect(yearTotal(withBudget)).toMatchObject({ spent: 4800, accessories: 0, spareParts: 2400 });
    expect(monthTotal(withBudget.months[0])).toMatchObject({ spent: 4000, spareParts: 1600 });

    const without = toBudgetYear(2026, makeBootstrap(null, [], [100, 250], [], [], [0, 50]), []);
    expect(sparePartsInYear(without)).toBe(50);
  });

  it('knows how much of the spending went on publications', () => {
    const records = [makeRecord({ month: 1, actualSpend: 4000, publicationsSpend: 700 })];
    const withBudget = toBudgetYear(2026, makeBootstrap(makeConfig(), records), []);
    expect(yearTotal(withBudget)).toMatchObject({ spent: 4000, publications: 700 });
    expect(monthTotal(withBudget.months[0])).toMatchObject({ spent: 4000, publications: 700 });

    const without = toBudgetYear(
      2026,
      makeBootstrap(null, [], [100, 250], [], [], [], [0, 50]),
      []
    );
    expect(publicationsInYear(without)).toBe(50);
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

describe('yearChoices', () => {
  const recent = [2027, 2026, 2025, 2024, 2023, 2022];

  it('always has the last six years, with or without purchases', () => {
    expect(yearChoices(2027, [])).toEqual({ recent, older: [] });
    expect(yearChoices(2027, [2022, 2025, 2027])).toEqual({ recent, older: [] });
  });

  it('keeps the older years with purchases apart, newest first', () => {
    expect(yearChoices(2027, [2005, 2027, 2021, 2015])).toEqual({
      recent,
      older: [2021, 2015, 2005]
    });
  });
});
