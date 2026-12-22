import type { RailwayModel, RollingStock } from '$lib/types/railway-model';

/** The description names the model; without one it goes by its maker and product code */
export function modelTitle(
  model: Pick<RailwayModel, 'description' | 'manufacturer' | 'product_code'>
): string {
  return model.description?.trim() || `${model.manufacturer} ${model.product_code}`;
}

/** Cars have no motor, so control, interface, flywheel and depot never apply to them */
export function isCarCategory(category: string | null): boolean {
  return category === 'PASSENGER_CAR' || category === 'FREIGHT_CAR';
}

/** What enthusiasts call a powered vehicle by, such as "E.645 · II serie" */
export function seriesLabel(unit: RollingStock): string | null {
  if (unit.category === null || isCarCategory(unit.category)) return null;
  return [unit.series_code, unit.series_name].filter(Boolean).join(' · ') || null;
}

/** Unknown as soon as one length is missing, as a partial sum would be misleading */
export function totalLengthMm(units: RollingStock[]): number | null {
  let total = 0;
  for (const { length_mm } of units) {
    if (length_mm === null) return null;
    total += length_mm;
  }
  return units.length > 0 ? Math.round(total * 10) / 10 : null;
}

export function sharedLivery(units: RollingStock[]): string | null {
  const livery = units[0]?.livery ?? null;
  return units.every((unit) => unit.livery === livery) ? livery : null;
}
