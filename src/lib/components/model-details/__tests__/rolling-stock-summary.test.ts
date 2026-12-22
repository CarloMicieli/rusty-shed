import { describe, expect, it } from 'vitest';
import type { RollingStock } from '$lib/types/railway-model';
import {
  modelTitle,
  seriesLabel,
  sharedLivery,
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

  it.each(['PASSENGER_CAR', 'FREIGHT_CAR', null])('has none for %s', (category) => {
    expect(seriesLabel(unit({ category, series_code: 'Bz' }))).toBeNull();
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

describe('sharedLivery', () => {
  it('is only there when all units have it', () => {
    const grey = unit({ livery: 'grigio ardesia' });
    expect(sharedLivery([grey, grey])).toBe('grigio ardesia');
    expect(sharedLivery([grey, unit({ livery: 'castano' })])).toBeNull();
    expect(sharedLivery([grey, unit({ livery: null })])).toBeNull();
  });
});
