import { describe, expect, it } from 'vitest';
import { chartScale } from '#lib/components/charts/chart-scale.ts';

describe('chartScale', () => {
  it.each([
    { highest: 0, intervals: 4, max: 100, step: 100 },
    { highest: 50, intervals: 4, max: 100, step: 100 },
    { highest: 2000, intervals: 2, max: 2000, step: 1000 },
    { highest: 31_000, intervals: 4, max: 40_000, step: 10_000 },
    { highest: 123_456, intervals: 4, max: 150_000, step: 50_000 },
    { highest: 987_654_321, intervals: 4, max: 1_000_000_000, step: 500_000_000 }
  ])('rounds $highest up to $max', ({ highest, intervals, max, step }) => {
    const scale = chartScale(highest, intervals);
    expect(scale.max).toBe(max);
    expect(scale.ticks[0]).toBe(0);
    expect(scale.ticks[1]).toBe(step);
    expect(scale.ticks.at(-1)).toBe(max);
    expect(scale.ticks.length).toBeLessThanOrEqual(intervals + 1);
  });
});
