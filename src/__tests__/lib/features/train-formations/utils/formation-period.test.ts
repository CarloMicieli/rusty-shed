import { describe, expect, it } from 'vitest';
import {
  epochWarning,
  yearsWarning
} from '#lib/features/train-formations/utils/formation-period.ts';

const period = (epoch: string | null, start_year: number | null, end_year = start_year) => ({
  epoch,
  start_year,
  end_year
});

describe('yearsWarning', () => {
  it('tells when the years are not of the epoch', () => {
    expect(yearsWarning(period('VI', 1960))).toBe("1960 doesn't fit epoch VI");
  });

  it.each([period('III', 1960), period(null, 1960), period('VI', null)])(
    'has nothing to say about %o',
    (formation) => expect(yearsWarning(formation)).toBeNull()
  );
});

describe('epochWarning', () => {
  it('compares a model with the epoch of the train', () => {
    expect(epochWarning('III', period('V', 1992))).toBe("Epoch III doesn't fit this train (V)");
    expect(epochWarning('IV/V', period('V', 1992))).toBeNull();
  });

  it('compares it with the years of a train without an epoch', () => {
    expect(epochWarning('VI', period(null, 1992))).toBe("Epoch VI doesn't fit this train (1992)");
    expect(epochWarning('V', period(null, 1992))).toBeNull();
  });

  it('needs to know both times', () => {
    expect(epochWarning(null, period('V', 1992))).toBeNull();
    expect(epochWarning('III', period(null, null))).toBeNull();
  });
});
