import type { RailwayModel, RollingStock } from '#lib/types/railway-model.ts';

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

export function poweredUnits(units: RollingStock[]): RollingStock[] {
  return units.filter(({ category }) => !isCarCategory(category));
}

/** What enthusiasts call a vehicle by, such as "E.645 · II serie" */
export function seriesLabel(unit: RollingStock): string | null {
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

export interface ModelLength {
  value: number | null;
  /** The length of the only vehicle, the total stated by the maker, or the sum of the vehicles */
  source: 'unit' | 'recorded' | 'sum';
}

export function modelLength(
  model: Pick<RailwayModel, 'rolling_stock' | 'total_length_mm'>
): ModelLength {
  const units = model.rolling_stock;
  if (units.length === 1) return { value: units[0].length_mm, source: 'unit' };
  if (model.total_length_mm) return { value: model.total_length_mm, source: 'recorded' };
  return { value: totalLengthMm(units), source: 'sum' };
}

/** The whole set has to get round the curve, so the most demanding vehicle decides */
export function largestMinimumRadius(units: RollingStock[]): number | null {
  const radii = units.flatMap(({ minimum_radius_mm }) => minimum_radius_mm ?? []);
  return radii.length > 0 ? Math.max(...radii) : null;
}

/** Whether all units have the same value, or all of them have none. False without units. */
export function isShared(units: RollingStock[], pick: (unit: RollingStock) => unknown): boolean {
  return (
    units.length > 0 && units.every((unit) => (pick(unit) ?? null) === (pick(units[0]) ?? null))
  );
}

/** What the units have in common, which is shown once for all of them */
export interface SharedFacts {
  company: boolean;
  series: boolean;
  livery: boolean;
  /** Of the powered units, the only ones they apply to */
  control: boolean;
  dccInterface: boolean;
  minimumRadius: boolean;
}

export function sharedFacts(units: RollingStock[]): SharedFacts {
  const powered = poweredUnits(units);
  // Classes and liveries belong to a company: the same name can be another one elsewhere
  const company = isShared(units, (unit) => unit.railway_company);
  return {
    company,
    series: company && isShared(units, seriesLabel),
    livery: company && isShared(units, (unit) => unit.livery),
    control: isShared(powered, (unit) => unit.control_type),
    dccInterface: isShared(powered, (unit) => unit.dcc_interface),
    minimumRadius: isShared(units, (unit) => unit.minimum_radius_mm)
  };
}
