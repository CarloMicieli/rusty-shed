import type {
  BodyShellType,
  ChassisType,
  FeatureFlag,
  RollingStockCategory,
  RollingStockDetails_Serialize
} from '#lib/bindings.ts';
import { getControlOptions } from '#lib/components/model-details/components/constants.ts';
import { getServiceLevelOptions } from '#lib/features/prototypes/utils/vehicle-options.ts';
import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
import * as m from '#lib/paraglide/messages.js';

const MM_PER_INCH = 25.4;

export interface DetailRow {
  label: string;
  value: string;
}

function flagLabel(flag: FeatureFlag | null | undefined): string | null {
  if (flag === 'YES') return m.catalogue_details_yes();
  if (flag === 'NO') return m.catalogue_details_no();
  return null;
}

function materialLabel(material: BodyShellType | ChassisType | null | undefined): string | null {
  if (material === 'PLASTIC') return m.model_detail_chassis_plastic();
  if (material === 'METAL_DIE_CAST') return m.model_detail_chassis_metal_die_cast();
  return null;
}

function optionLabel(
  options: { id: string; label: string }[],
  id: string | null | undefined
): string | null {
  return id ? (options.find((option) => option.id === id)?.label ?? null) : null;
}

/** NEM_362 is written as NEM 362 */
function standardLabel(standard: string | null | undefined): string | null {
  return standard?.replaceAll('_', ' ') ?? null;
}

function lengthLabel(length: RollingStockDetails_Serialize['lengthOverBuffers']): string | null {
  if (length?.millimeters) return regionalManager.formatLength(Number(length.millimeters));
  if (length?.inches) {
    return regionalManager.formatLength(Math.round(Number(length.inches) * MM_PER_INCH * 10) / 10);
  }
  return null;
}

/**
 * Lists the known details of a rolling stock, leaving out the ones that are not
 * saved for its category.
 */
export function summarizeDetails(
  details: RollingStockDetails_Serialize,
  category: RollingStockCategory | null
): DetailRow[] {
  const specs = details.technicalSpecifications;
  const socket = specs?.coupling?.socket;
  const isPowered = category !== 'PASSENGER_CAR' && category !== 'FREIGHT_CAR';
  const hasServiceLevel = category === null || category === 'PASSENGER_CAR';

  const rows: [label: string, value: string | null | undefined][] = [
    [m.rolling_stock_field_friendly_name(), details.friendlyName],
    [m.rolling_stock_field_livery(), details.livery],
    [m.form_new_model_series(), details.series],
    [m.rolling_stock_field_depot(), isPowered ? details.depot : null],
    [
      m.rolling_stock_field_service_level(),
      hasServiceLevel ? optionLabel(getServiceLevelOptions(), details.serviceLevel) : null
    ],
    [
      m.specs_drawer_field_is_dummy(),
      isPowered && details.isDummy ? m.catalogue_details_yes() : null
    ],
    [m.catalogue_details_length(), lengthLabel(details.lengthOverBuffers)],
    [
      m.specs_drawer_field_control_type(),
      isPowered ? optionLabel(getControlOptions(), details.control) : null
    ],
    [m.specs_drawer_field_dcc_interface(), isPowered ? standardLabel(details.dccInterface) : null],
    [
      m.vehicle_minimum_radius(),
      specs?.minimum_radius ? regionalManager.formatLength(Number(specs.minimum_radius)) : null
    ],
    [
      m.specs_drawer_field_coupling_socket(),
      socket === 'NONE' ? m.model_detail_coupler_none() : standardLabel(socket)
    ],
    [m.specs_drawer_field_close_coupling(), flagLabel(specs?.coupling?.close_couplers)],
    [m.specs_drawer_field_digital_shunting(), flagLabel(specs?.coupling?.digital_shunting)],
    [m.specs_drawer_field_flywheel(), flagLabel(specs?.flywheel_fitted)],
    [m.specs_drawer_field_body_material(), materialLabel(specs?.body_shell)],
    [m.specs_drawer_field_chassis_material(), materialLabel(specs?.chassis)],
    [m.specs_drawer_field_headlights(), flagLabel(specs?.lights)],
    [m.vehicle_interior_lights(), flagLabel(specs?.interior_lights)],
    [m.specs_drawer_field_sprung_buffers(), flagLabel(specs?.sprung_buffers)]
  ];

  return rows.flatMap(([label, value]) => (value ? [{ label, value }] : []));
}
