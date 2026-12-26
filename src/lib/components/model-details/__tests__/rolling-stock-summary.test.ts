import { describe, expect, it } from 'vitest';
import type { RollingStock } from '#lib/types/railway-model.ts';
import {
  largestMinimumRadius,
  modelLength,
  modelTitle,
  seriesLabel,
  sharedFacts,
  totalLengthMm
} from '../components/rolling-stock-summary';

const unit = (overrides: Partial<RollingStock>) => overrides as RollingStock;

describe('modelTitle', () => {
  const model = { manufacturer: 'A.C.M.E.', product_code: '51243' };

  it('prefers the description', () => {
    expect(modelTitle({ ...model, description: 'FS E.645' })).toBe('FS E.645');
  });

  it.each([null, '', '  '])('falls back to maker and product code for %j', (description) => {
    expect(modelTitle({ ...model, description })).toBe('A.C.M.E. 51243');
  });
});

describe('seriesLabel', () => {
  it('joins code and series, or shows the code alone', () => {
    const loco = { category: 'LOCOMOTIVE', series_code: 'E.645' };
    expect(seriesLabel(unit({ ...loco, series_name: 'II serie' }))).toBe('E.645 · II serie');
    expect(seriesLabel(unit({ ...loco, series_name: null }))).toBe('E.645');
  });

  it('names cars too', () => {
    expect(seriesLabel(unit({ category: 'PASSENGER_CAR', series_code: 'Bz' }))).toBe('Bz');
    expect(seriesLabel(unit({ series_code: '' }))).toBeNull();
  });
});

describe('totalLengthMm', () => {
  it('adds up different lengths without rounding noise', () => {
    expect(totalLengthMm([unit({ length_mm: 210.1 }), unit({ length_mm: 195.2 })])).toBe(405.3);
  });

  it('is unknown when any length is missing', () => {
    expect(totalLengthMm([unit({ length_mm: 210 }), unit({ length_mm: null })])).toBeNull();
    expect(totalLengthMm([])).toBeNull();
  });
});

describe('modelLength', () => {
  const units = [unit({ length_mm: 300 }), unit({ length_mm: 303.5 })];

  it('is the one of a single vehicle, whatever the total', () => {
    const model = { rolling_stock: [unit({ length_mm: 206 })], total_length_mm: 919 };
    expect(modelLength(model)).toEqual({ value: 206, source: 'unit' });
  });

  it('prefers the total stated by the maker to the sum', () => {
    expect(modelLength({ rolling_stock: units, total_length_mm: 599 })).toEqual({
      value: 599,
      source: 'recorded'
    });
    expect(modelLength({ rolling_stock: units, total_length_mm: null })).toEqual({
      value: 603.5,
      source: 'sum'
    });
  });

  it('has no sum when a length is missing', () => {
    const rolling_stock = [...units, unit({ length_mm: null })];
    expect(modelLength({ rolling_stock })).toEqual({ value: null, source: 'sum' });
  });
});

describe('largestMinimumRadius', () => {
  it('ignores the units without one', () => {
    const radii = [360, null, 420].map((minimum_radius_mm) => unit({ minimum_radius_mm }));
    expect(largestMinimumRadius(radii)).toBe(420);
    expect(largestMinimumRadius([unit({})])).toBeNull();
  });
});

describe('sharedFacts', () => {
  const grey = unit({ category: 'LOCOMOTIVE', railway_company: 'FS', livery: 'grigio ardesia' });

  it('needs all units to have the same livery', () => {
    expect(sharedFacts([grey, grey]).livery).toBe(true);
    expect(sharedFacts([grey, { ...grey, livery: 'castano' }]).livery).toBe(false);
    expect(sharedFacts([grey, { ...grey, livery: null }]).livery).toBe(false);
  });

  it('does not mix up companies', () => {
    const other = { ...grey, railway_company: 'DB' };
    expect(sharedFacts([grey, other])).toMatchObject({
      company: false,
      series: false,
      livery: false
    });
  });

  it('compares the control of powered units only', () => {
    const car = unit({ category: 'PASSENGER_CAR', control_type: null });
    const loco = { ...grey, control_type: 'DCC_SOUND' };
    expect(sharedFacts([loco, car]).control).toBe(true);
    expect(sharedFacts([loco, { ...grey, control_type: null }]).control).toBe(false);
    expect(sharedFacts([car]).control).toBe(false);
  });
});
