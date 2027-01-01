import type { DepotRollingStockView, Scale } from '#lib/bindings.ts';
import { controlLabel } from '#lib/utils/enum-options.ts';
import { vehicleName } from '#lib/utils/vehicle-name.ts';

export const DEPOT_GROUPS = [
  'locomotives',
  'railcarsAndMultipleUnits',
  'passengerCars',
  'freightCars'
] as const;

export type DepotGroupId = (typeof DEPOT_GROUPS)[number];

/** A vehicle as the depot shows it */
export interface DepotVehicle {
  id: string;
  collectionItemId: string;
  railwayModelId: string;
  group: DepotGroupId;
  title: string;
  /** Description of the model, when the title doesn't already show it */
  description: string | null;
  company: string | null;
  livery: string | null;
  /** The class of the real vehicle */
  prototype: string | null;
  scale: Scale;
  epoch: string | null;
  manufacturer: string;
  productCode: string;
  dccAddress: number | null;
  /** How ready for DCC the vehicle is, when it has no address yet */
  control: string | null;
}

export interface DepotGroup {
  id: DepotGroupId;
  vehicles: DepotVehicle[];
}

export type DepotSortKey = 'title' | 'company' | 'livery' | 'epoch' | 'productCode' | 'dccAddress';

export interface DepotSort {
  key: DepotSortKey;
  descending: boolean;
}

const GROUP_BY_CATEGORY: Record<DepotRollingStockView['category'], DepotGroupId> = {
  LOCOMOTIVE: 'locomotives',
  ELECTRIC_MULTIPLE_UNIT: 'railcarsAndMultipleUnits',
  RAILCAR: 'railcarsAndMultipleUnits',
  PASSENGER_CAR: 'passengerCars',
  FREIGHT_CAR: 'freightCars'
};

// Numeric, so that road number 9 comes before 10
const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

export function toDepotVehicle(view: DepotRollingStockView): DepotVehicle {
  const name = vehicleName(view.seriesCode, view.roadNumber);
  const dccAddress = view.dccAddress ?? null;
  return {
    id: view.id,
    collectionItemId: view.collectionItemId,
    railwayModelId: view.railwayModelId,
    group: GROUP_BY_CATEGORY[view.category],
    title: name ?? view.description,
    description: name ? view.description : null,
    company: view.railwayCompanyName ?? null,
    livery: view.livery ?? null,
    prototype: view.seriesCode ?? null,
    scale: view.scale,
    epoch: view.epoch ?? null,
    manufacturer: view.manufacturerName,
    productCode: view.productCode,
    dccAddress,
    control: dccAddress === null ? controlLabel(view.control) : null
  };
}

/** Looks for the text in everything that describes the vehicle itself */
export function matchesQuery(vehicle: DepotVehicle, query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return [
    vehicle.title,
    vehicle.description,
    vehicle.company,
    vehicle.livery,
    vehicle.epoch,
    `${vehicle.manufacturer} ${vehicle.productCode}`,
    vehicle.dccAddress,
    vehicle.control
  ].some((value) => value !== null && String(value).toLowerCase().includes(q));
}

/** Vehicles without a value go last in either direction; equal ones are sorted by title. */
export function sortVehicles(vehicles: DepotVehicle[], sort: DepotSort): DepotVehicle[] {
  const direction = sort.descending ? -1 : 1;
  return [...vehicles].sort((a, b) => {
    const left = a[sort.key];
    const right = b[sort.key];
    if (left !== right) {
      if (left === null) return 1;
      if (right === null) return -1;
      const order = collator.compare(String(left), String(right));
      if (order !== 0) return order * direction;
    }
    return collator.compare(a.title, b.title);
  });
}

/** Splits the vehicles by kind, leaving out the kinds with none. */
export function groupVehicles(vehicles: DepotVehicle[]): DepotGroup[] {
  return DEPOT_GROUPS.map((id) => ({
    id,
    vehicles: vehicles.filter((vehicle) => vehicle.group === id)
  })).filter((group) => group.vehicles.length > 0);
}
