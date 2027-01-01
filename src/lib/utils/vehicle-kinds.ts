import type { RollingStockCategory } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

/** How the lists of vehicles are split, with railcars and multiple units together */
export const VEHICLE_KINDS = [
  'locomotives',
  'railcarsAndMultipleUnits',
  'passengerCars',
  'freightCars'
] as const;

export type VehicleKind = (typeof VEHICLE_KINDS)[number];

const KIND_BY_CATEGORY: Record<RollingStockCategory, VehicleKind> = {
  LOCOMOTIVE: 'locomotives',
  ELECTRIC_MULTIPLE_UNIT: 'railcarsAndMultipleUnits',
  RAILCAR: 'railcarsAndMultipleUnits',
  PASSENGER_CAR: 'passengerCars',
  FREIGHT_CAR: 'freightCars'
};

export function vehicleKind(category: RollingStockCategory): VehicleKind {
  return KIND_BY_CATEGORY[category];
}

export function vehicleKindLabel(kind: VehicleKind): string {
  switch (kind) {
    case 'locomotives':
      return m.depot_locomotives_title();
    case 'railcarsAndMultipleUnits':
      return m.depot_railcars_and_emu_title();
    case 'passengerCars':
      return m.depot_passenger_cars_title();
    case 'freightCars':
      return m.depot_freight_cars_title();
  }
}
