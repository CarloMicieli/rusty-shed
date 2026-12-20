import type {
  FormationElementView,
  PrototypeGroupView,
  PrototypeView,
  TrainFormationDetail,
  TrainFormationSummary
} from '$lib/bindings';
import type { DepotGroupId, DepotVehicle } from '$lib/features/depot/utils/depot-vehicles';
import * as m from '$lib/paraglide/messages.js';
import { vehicleName } from '$lib/utils/vehicle-name';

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
  return VEHICLE_KINDS.find((kind) => kind === prototype.specification_type) ?? 'PASSENGER_CAR';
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

/** What the prototype is, below its series: "Littorina · Railcar" */
export function prototypeDetails(prototype: PrototypeView): string {
  return [prototype.friendly_name, kindLabel(vehicleKind(prototype))].filter(Boolean).join(' · ');
}

/** The model the user runs in this place of the train */
export function assignedVehicleLabel(element: FormationElementView): string | null {
  const vehicle = element.assigned_vehicle;
  if (!vehicle) return null;
  const name = vehicleName(vehicle.series_code, vehicle.road_number);
  return [name, vehicle.livery].filter(Boolean).join(' · ') || element.prototype.series_code;
}

/** "1971–1979", with an open end when only one of the years is known */
export function yearRange(formation: TrainFormationDetail): string | null {
  const start = formation.start_year ?? '';
  const end = formation.end_year ?? '';
  if (start === '' && end === '') return null;
  return start === end ? String(start) : `${start}–${end}`;
}

export function formationMatches(formation: TrainFormationSummary, query: string): boolean {
  return includesText([formation.name, formation.category?.name, formation.epoch], query);
}

/** The prototypes of a kind that match the search, leaving out companies with none */
export function filterPrototypes(
  groups: PrototypeGroupView[],
  query: string,
  kind: VehicleKind | null
): PrototypeGroupView[] {
  return groups
    .map((group) => ({
      ...group,
      prototypes: group.prototypes.filter(
        (prototype) =>
          (kind === null || prototype.specification_type === kind) &&
          includesText([prototype.series_code, prototype.friendly_name, group.company_name], query)
      )
    }))
    .filter((group) => group.prototypes.length > 0);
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
  const isSameSeries = (vehicle: DepotVehicle) => isOfSeries(vehicle.title, prototype.series_code);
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
