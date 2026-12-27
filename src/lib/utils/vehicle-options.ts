import type { RollingStockCategory } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export interface LabelledOption {
  id: string;
  label: string;
}

// The labels are translated, so these lists are functions: a constant would keep the language
// that was active when the module was first loaded.

export function getCategoryOptions(): LabelledOption[] {
  return [
    { id: 'LOCOMOTIVE', label: m.constants_rolling_stock_categories_locomotive() },
    { id: 'FREIGHT_CAR', label: m.constants_rolling_stock_categories_freight_car() },
    { id: 'PASSENGER_CAR', label: m.constants_rolling_stock_categories_passenger_car() },
    {
      id: 'ELECTRIC_MULTIPLE_UNIT',
      label: m.constants_rolling_stock_categories_electric_multiple_unit()
    },
    { id: 'RAILCAR', label: m.constants_rolling_stock_categories_railcar() }
  ];
}

function getLocomotiveTypeOptions(): LabelledOption[] {
  return [
    { id: 'STEAM_LOCOMOTIVE', label: m.constants_locomotive_types_steam_locomotive() },
    { id: 'DIESEL_LOCOMOTIVE', label: m.constants_locomotive_types_diesel_locomotive() },
    { id: 'ELECTRIC_LOCOMOTIVE', label: m.constants_locomotive_types_electric_locomotive() }
  ];
}

function getFreightCarTypeOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'AUTO_TRANSPORT_CARS', label: m.constants_freight_car_types_auto_transport_cars() },
    { id: 'BRAKE_WAGON', label: m.constants_freight_car_types_brake_wagon() },
    { id: 'CLOSED_CARGO_VEHICLE', label: m.constants_freight_car_types_closed_cargo_vehicle() },
    { id: 'CONTAINER_CARS', label: m.constants_freight_car_types_container_cars() },
    { id: 'COVERED_FREIGHT_CARS', label: m.constants_freight_car_types_covered_freight_cars() },
    { id: 'DEEP_WELL_FLAT_CARS', label: m.constants_freight_car_types_deep_well_flat_cars() },
    { id: 'DUMP_CARS', label: m.constants_freight_car_types_dump_cars() },
    { id: 'FLAT_WAGON', label: m.constants_freight_car_types_flat_wagon() },
    { id: 'GONDOLA', label: m.constants_freight_car_types_gondola() },
    { id: 'HEAVY_GOODS_WAGONS', label: m.constants_freight_car_types_heavy_goods_wagons() },
    { id: 'HINGED_COVER_WAGONS', label: m.constants_freight_car_types_hinged_cover_wagons() },
    { id: 'HOPPER_WAGON', label: m.constants_freight_car_types_hopper_wagon() },
    { id: 'REFRIGERATOR_CARS', label: m.constants_freight_car_types_refrigerator_cars() },
    { id: 'SILO_CONTAINER_CARS', label: m.constants_freight_car_types_silo_container_cars() },
    { id: 'SLIDE_TARPAULIN_WAGON', label: m.constants_freight_car_types_slide_tarpaulin_wagon() },
    { id: 'SLIDING_WALL_BOXCARS', label: m.constants_freight_car_types_sliding_wall_boxcars() },
    { id: 'SPECIAL_TRANSPORT', label: m.constants_freight_car_types_special_transport() },
    { id: 'STAKE_WAGONS', label: m.constants_freight_car_types_stake_wagons() },
    { id: 'SWING_ROOF_WAGON', label: m.constants_freight_car_types_swing_roof_wagon() },
    { id: 'TANK_CARS', label: m.constants_freight_car_types_tank_cars() },
    { id: 'TELESCOPE_HOOD_WAGONS', label: m.constants_freight_car_types_telescope_hood_wagons() }
  ];
}

function getPassengerCarTypeOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'BAGGAGE_CAR', label: m.constants_passenger_car_types_baggage_car() },
    { id: 'BUFFET_CAR', label: m.constants_passenger_car_types_buffet_car() },
    { id: 'COMBINE_CAR', label: m.constants_passenger_car_types_combine_car() },
    { id: 'COMPARTMENT_COACH', label: m.constants_passenger_car_types_compartment_coach() },
    { id: 'DINING_CAR', label: m.constants_passenger_car_types_dining_car() },
    { id: 'DOUBLE_DECKER', label: m.constants_passenger_car_types_double_decker() },
    { id: 'DOME_CAR', label: m.constants_passenger_car_types_dome_car() },
    { id: 'DRIVING_TRAILER', label: m.constants_passenger_car_types_driving_trailer() },
    { id: 'LOUNGE', label: m.constants_passenger_car_types_lounge() },
    { id: 'OBSERVATION', label: m.constants_passenger_car_types_observation() },
    { id: 'OPEN_COACH', label: m.constants_passenger_car_types_open_coach() },
    { id: 'RAILWAY_POST_OFFICE', label: m.constants_passenger_car_types_railway_post_office() },
    { id: 'SLEEPING_CAR', label: m.constants_passenger_car_types_sleeping_car() },
    { id: 'SLEEPERETTE', label: m.constants_passenger_car_types_sleeperette() }
  ];
}

function getElectricMultipleUnitTypeOptions(): LabelledOption[] {
  return [
    { id: 'DRIVING_CAR', label: m.constants_electric_multiple_unit_types_driving_car() },
    { id: 'HIGH_SPEED_TRAIN', label: m.constants_electric_multiple_unit_types_high_speed_train() },
    { id: 'MOTOR_CAR', label: m.constants_electric_multiple_unit_types_motor_car() },
    { id: 'POWER_CAR', label: m.constants_electric_multiple_unit_types_power_car() },
    { id: 'TRAILER_CAR', label: m.constants_electric_multiple_unit_types_trailer_car() },
    { id: 'TRAIN_SET', label: m.constants_electric_multiple_unit_types_train_set() }
  ];
}

function getRailcarTypeOptions(): LabelledOption[] {
  return [
    { id: 'POWER_CAR', label: m.constants_railcar_types_power_car() },
    { id: 'TRAILER_CAR', label: m.constants_railcar_types_trailer_car() },
    { id: 'TRAILER_BAGGAGE_CAR', label: m.constants_railcar_types_trailer_baggage_car() }
  ];
}

export function getServiceLevelOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'FIRST', label: m.constants_service_levels_first() },
    { id: 'SECOND', label: m.constants_service_levels_second() },
    { id: 'THIRD', label: m.constants_service_levels_third() },
    { id: 'FIRST_SECOND', label: m.constants_service_levels_first_second() },
    { id: 'SECOND_THIRD', label: m.constants_service_levels_second_third() },
    { id: 'FIRST_SECOND_THIRD', label: m.constants_service_levels_first_second_third() }
  ];
}

export function getSubcategoryOptions(category: RollingStockCategory | null): LabelledOption[] {
  switch (category) {
    case 'LOCOMOTIVE':
      return getLocomotiveTypeOptions();
    case 'FREIGHT_CAR':
      return getFreightCarTypeOptions();
    case 'PASSENGER_CAR':
      return getPassengerCarTypeOptions();
    case 'ELECTRIC_MULTIPLE_UNIT':
      return getElectricMultipleUnitTypeOptions();
    case 'RAILCAR':
      return getRailcarTypeOptions();
    default:
      return [];
  }
}

export function getControlOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'DCC_READY', label: m.model_detail_control_dcc_ready() },
    { id: 'DCC_FITTED', label: m.model_detail_control_dcc_fitted() },
    { id: 'DCC_SOUND', label: m.model_detail_control_dcc_sound() },
    { id: 'NO_DCC', label: m.model_detail_control_analogue() }
  ];
}

export function getDccInterfaceOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'NEM_651', label: 'NEM 651' },
    { id: 'NEM_652', label: 'NEM 652' },
    { id: 'NEM_654', label: 'NEM 654' },
    { id: 'PLUX_8', label: 'PluX 8' },
    { id: 'PLUX_12', label: 'PluX 12' },
    { id: 'PLUX_16', label: 'PluX 16' },
    { id: 'PLUX_22', label: 'PluX 22' },
    { id: 'NEXT_18', label: 'Next18' },
    { id: 'NEXT_18_S', label: 'Next18-S' },
    { id: 'MTC_21', label: 'MTC 21' },
    { id: 'WIRES', label: m.model_detail_coupler_wires() }
  ];
}

export function getCouplingSocketOptions(): LabelledOption[] {
  return [
    { id: '', label: '—' },
    { id: 'NONE', label: m.model_detail_coupler_none() },
    { id: 'NEM_355', label: 'NEM 355' },
    { id: 'NEM_356', label: 'NEM 356' },
    { id: 'NEM_357', label: 'NEM 357' },
    { id: 'NEM_359', label: 'NEM 359' },
    { id: 'NEM_360', label: 'NEM 360' },
    { id: 'NEM_362', label: 'NEM 362' },
    { id: 'NEM_365', label: 'NEM 365' }
  ];
}
