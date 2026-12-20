import * as m from '$lib/paraglide/messages.js';
import type { DepotGroupId } from './depot-vehicles';

export function groupTitle(id: DepotGroupId): string {
  switch (id) {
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
