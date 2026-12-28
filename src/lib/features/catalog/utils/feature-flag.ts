import type { FeatureFlag } from '#lib/bindings.ts';

/** Null when the feature doesn't apply, or when nobody knows */
export function flagToBoolean(flag: FeatureFlag | null | undefined): boolean | null {
  if (flag === 'YES') return true;
  if (flag === 'NO') return false;
  return null;
}
