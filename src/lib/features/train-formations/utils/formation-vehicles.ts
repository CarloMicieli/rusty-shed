import type {
  Closeness,
  FormationCandidateView,
  FormationElementView,
  PrototypeView,
  TrainFormationSummary,
  TrainRoute
} from '#lib/bindings.ts';
import type { DepotVehicle } from '#lib/features/depot/index.ts';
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

/** The livery to draw: the one of the model, or else the one that the real vehicle had */
export function elementLivery({
  assigned_vehicle,
  details
}: Pick<FormationElementView, 'assigned_vehicle' | 'details'>): string | null {
  return assigned_vehicle?.livery_id ?? details.livery_id ?? null;
}

type Years = Pick<TrainFormationSummary, 'start_year' | 'end_year'>;

/** "1971–1979", with an open end when only one of the years is known */
export function yearRange(formation: Years): string | null {
  const start = formation.start_year ?? '';
  const end = formation.end_year ?? '';
  if (start === '' && end === '') return null;
  return start === end ? String(start) : `${start}–${end}`;
}

/** "TEE 57 · Milano → Zürich", as far as it is known */
export function routeLabel({ origin, destination, train_number }: TrainRoute): string {
  const run = origin || destination ? [origin, '→', destination].filter(Boolean).join(' ') : null;
  return [train_number, run].filter(Boolean).join(' · ');
}

export function formationMatches(formation: TrainFormationSummary, query: string): boolean {
  const { name, category, epoch, route } = formation;
  return (
    includesText(
      [
        name,
        category && categoryName(category),
        epoch,
        yearRange(formation),
        route.train_number,
        route.origin,
        route.destination
      ],
      query
    ) || ranInYear(formation, query)
  );
}

/** Whether the text is a year in which the train ran, without an end if none is known */
function ranInYear({ start_year, end_year }: Years, query: string): boolean {
  if (!/^\d{4}$/.test(query.trim())) return false;
  if (start_year === null && end_year === null) return false;
  const year = Number(query);
  return (start_year ?? year) <= year && year <= (end_year ?? year);
}

/** The groups of the models to choose from, the best ones first */
const CLOSENESS = ['PROTOTYPE', 'FAMILY_AND_TYPE', 'FAMILY', 'OTHER'] as const;

export interface CandidateGroup {
  id: Closeness;
  items: { vehicle: DepotVehicle; candidate: FormationCandidateView }[];
}

/** Whether a wagon would take the place of a coach, as a van that was catalogued as a wagon */
export function isWagonForCoach(
  { prototype }: Pick<FormationElementView, 'prototype'>,
  { facts }: Pick<FormationCandidateView, 'facts'>
): boolean {
  return prototype.category === 'PASSENGER_CAR' && facts.category === 'FREIGHT_CAR';
}

/**
 * The models that can take a place, without the ones that are in the train already. Wagons come
 * after all the coaches.
 */
export function candidateGroups(
  place: Pick<FormationElementView, 'prototype'>,
  candidates: FormationCandidateView[],
  vehicles: DepotVehicle[],
  elements: FormationElementView[]
): CandidateGroup[] {
  const taken = new Set(elements.map((element) => element.owned_rolling_stock_id));
  const byId = new Map(vehicles.map((vehicle) => [vehicle.id, vehicle]));
  const items = candidates
    .flatMap((candidate) => {
      const vehicle = byId.get(candidate.owned_rolling_stock_id);
      return vehicle && !taken.has(vehicle.id) ? [{ vehicle, candidate }] : [];
    })
    .sort(
      (a, b) =>
        Number(isWagonForCoach(place, a.candidate)) - Number(isWagonForCoach(place, b.candidate)) ||
        a.vehicle.title.localeCompare(b.vehicle.title, undefined, { numeric: true })
    );
  return CLOSENESS.map((id) => ({
    id,
    items: items.filter(({ candidate }) => candidate.comparison.closeness === id)
  })).filter((group) => group.items.length > 0);
}

/** The first place without a model after the given one, starting again from the head of the train */
export function nextEmptyPlace(
  elements: FormationElementView[],
  currentId: string
): FormationElementView | null {
  const current = elements.findIndex(({ id }) => id === currentId);
  const others = [...elements.slice(current + 1), ...elements.slice(0, Math.max(current, 0))];
  return others.find((element) => !element.assigned_vehicle) ?? null;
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
