import type { FormationElementView, PrototypeView, TrainFormationSummary } from '#lib/bindings.ts';
import type { DepotGroupId, DepotVehicle } from '#lib/features/depot/index.ts';
import * as m from '#lib/paraglide/messages.js';
import { vehicleName } from '#lib/utils/vehicle-name.ts';
import { categoryName } from './category-name';

export const VEHICLE_KINDS = [
  'LOCOMOTIVE',
  'PASSENGER_CAR',
  'FREIGHT_CAR',
  'RAILCAR',
  'ELECTRIC_MULTIPLE_UNIT'
] as const;

export type VehicleKind = (typeof VEHICLE_KINDS)[number];

/** The kinds that can be assigned to each other are in the same depot group */
const DEPOT_GROUP_BY_KIND: Record<VehicleKind, DepotGroupId> = {
  LOCOMOTIVE: 'locomotives',
  PASSENGER_CAR: 'passengerCars',
  FREIGHT_CAR: 'freightCars',
  RAILCAR: 'railcarsAndMultipleUnits',
  ELECTRIC_MULTIPLE_UNIT: 'railcarsAndMultipleUnits'
};

export function vehicleKind(prototype: PrototypeView): VehicleKind {
  return VEHICLE_KINDS.find((kind) => kind === prototype.category) ?? 'PASSENGER_CAR';
}

export function kindLabel(kind: VehicleKind): string {
  switch (kind) {
    case 'LOCOMOTIVE':
      return m.constants_rolling_stock_categories_locomotive();
    case 'PASSENGER_CAR':
      return m.constants_rolling_stock_categories_passenger_car();
    case 'FREIGHT_CAR':
      return m.constants_rolling_stock_categories_freight_car();
    case 'RAILCAR':
      return m.constants_rolling_stock_categories_railcar();
    case 'ELECTRIC_MULTIPLE_UNIT':
      return m.constants_rolling_stock_categories_electric_multiple_unit();
  }
}

/** What the prototype is, below its class: "Littorina · Railcar" */
export function prototypeDetails(prototype: PrototypeView): string {
  return [prototype.seriesLabel, prototype.friendlyName, kindLabel(vehicleKind(prototype))]
    .filter(Boolean)
    .join(' · ');
}

/** The model the user runs in this place of the train */
export function assignedVehicleLabel(element: FormationElementView): string | null {
  const vehicle = element.assigned_vehicle;
  if (!vehicle) return null;
  const name = vehicleName(vehicle.series_code, vehicle.road_number);
  return [name, vehicle.livery].filter(Boolean).join(' · ') || element.prototype.seriesCode;
}

type Years = Pick<TrainFormationSummary, 'start_year' | 'end_year'>;

/** "1971–1979", with an open end when only one of the years is known */
export function yearRange(formation: Years): string | null {
  const start = formation.start_year ?? '';
  const end = formation.end_year ?? '';
  if (start === '' && end === '') return null;
  return start === end ? String(start) : `${start}–${end}`;
}

export function formationMatches(formation: TrainFormationSummary, query: string): boolean {
  const { name, category, epoch } = formation;
  return (
    includesText([name, category && categoryName(category), epoch, yearRange(formation)], query) ||
    ranInYear(formation, query)
  );
}

/** Whether the text is a year in which the train ran, without an end if none is known */
function ranInYear({ start_year, end_year }: Years, query: string): boolean {
  if (!/^\d{4}$/.test(query.trim())) return false;
  if (start_year === null && end_year === null) return false;
  const year = Number(query);
  return (start_year ?? year) <= year && year <= (end_year ?? year);
}

/**
 * The owned vehicles that can take the place, split into those of the same series
 * and the rest. Leaves out the ones that are in the train already.
 */
export function assignableVehicles(
  prototype: PrototypeView,
  vehicles: DepotVehicle[],
  elements: FormationElementView[]
): { sameSeries: DepotVehicle[]; others: DepotVehicle[] } {
  const taken = new Set(elements.map((element) => element.owned_rolling_stock_id));
  const group = DEPOT_GROUP_BY_KIND[vehicleKind(prototype)];
  const candidates = vehicles
    .filter((vehicle) => vehicle.group === group && !taken.has(vehicle.id))
    .sort((a, b) => a.title.localeCompare(b.title, undefined, { numeric: true }));
  const isSameSeries = (vehicle: DepotVehicle) => isOfSeries(vehicle.title, prototype.seriesCode);
  return {
    sameSeries: candidates.filter(isSameSeries),
    others: candidates.filter((vehicle) => !isSameSeries(vehicle))
  };
}

/** "D445 1032" is a "D.445", but "E.4440" is not an "E.444" */
function isOfSeries(vehicleTitle: string, seriesCode: string): boolean {
  const parts = (text: string) => text.toLowerCase().match(/\p{L}+|\d+/gu) ?? [];
  // The catalogue notes the builder in brackets: "ALn 56 (Fiat)"
  const series = parts(seriesCode.replace(/\(.*\)/, ''));
  const title = parts(vehicleTitle);
  return series.length > 0 && series.every((part, index) => part === title[index]);
}

/** Moves an item to another position of a copy of the list */
export function moveItem<T>(items: T[], from: number, to: number): T[] {
  const moved = [...items];
  moved.splice(to, 0, ...moved.splice(from, 1));
  return moved;
}

function includesText(values: (string | null | undefined)[], query: string): boolean {
  const q = query.trim().toLowerCase();
  return values.some((value) => value?.toLowerCase().includes(q)) || q === '';
}
