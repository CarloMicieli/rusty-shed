import { describe, expect, it } from 'vitest';
import { epochMeetsYears, epochsMeet } from '#lib/utils/epochs.ts';

describe('epochsMeet', () => {
  it.each([
    ['IV', 'IV'],
    ['IVa', 'IV'],
    ['IV/V', 'V'],
    ['V', 'III/IV/V'],
    ['Vm', 'V'],
    ['vm', 'Vb'],
    ['banana', 'IV'],
    ['IV', '']
  ])('%s and %s', (a, b) => {
    expect(epochsMeet(a, b)).toBe(true);
    expect(epochsMeet(b, a)).toBe(true);
  });

  it.each([
    ['III', 'IV'],
    ['VI', 'IV/V'],
    ['IVa', 'IVb'],
    ['Vm', 'VI'],
    ['II', 'III']
  ])('not %s and %s', (a, b) => {
    expect(epochsMeet(a, b)).toBe(false);
    expect(epochsMeet(b, a)).toBe(false);
  });
});

describe('epochMeetsYears', () => {
  it.each([
    ['IV', 1974, 1982],
    ['IV', 1960, 1995],
    ['III', 1970, 1970],
    ['IV', 1970, 1970],
    ['IVb', 1972, 1972],
    ['III/IV', 1988, null],
    ['VI', 2090, null],
    ['VI', 1960, null],
    ['I', null, 1910],
    ['banana', 1960, 1960]
  ])('%s and %s–%s', (epoch, first, last) => {
    expect(epochMeetsYears(epoch, first, last)).toBe(true);
  });

  it.each([
    ['VI', 1960, 1960],
    ['III', 1992, 1992],
    ['IV', null, 1969],
    ['IV', 1991, null]
  ])('not %s and %s–%s', (epoch, first, last) => {
    expect(epochMeetsYears(epoch, first, last)).toBe(false);
  });
});
