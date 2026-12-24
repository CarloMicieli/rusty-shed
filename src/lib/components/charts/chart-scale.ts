export interface ChartScale {
  /** The value at the top of the chart, a round number at or above the highest one */
  max: number;
  /** Evenly spaced values from zero to `max`, for the grid lines */
  ticks: number[];
}

/** One whole unit of the currency, as amounts are in cents */
const SMALLEST_STEP = 100;

/** A scale with round values and at most `intervals` steps, for amounts in cents */
export function chartScale(highest: number, intervals: number): ChartScale {
  const rough = Math.max(highest / intervals, SMALLEST_STEP);
  const magnitude = 10 ** Math.floor(Math.log10(rough));
  const step = ([1, 2, 5].find((factor) => factor * magnitude >= rough) ?? 10) * magnitude;
  const count = Math.max(1, Math.ceil(highest / step));
  return {
    max: count * step,
    ticks: Array.from({ length: count + 1 }, (_, index) => index * step)
  };
}
