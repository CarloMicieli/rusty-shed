import type {
  Control,
  DccInterface,
  DecoderType,
  DigitalProtocol,
  DigitalRollingStockView,
  InstallableRollingStockView,
  Scale
} from '#lib/bindings.ts';
import { getDccInterfaceOptions } from '#lib/utils/vehicle-options.ts';
import type { SelectOption } from '#lib/types/select-option.ts';
import * as m from '#lib/paraglide/messages.js';
import { controlLabel } from '#lib/utils/enum-options.ts';
import { sortedBy, type Sort } from '#lib/utils/sorting.ts';
import { vehicleKind, type VehicleKind } from '#lib/utils/vehicle-kinds.ts';
import { vehicleName } from '#lib/utils/vehicle-name.ts';

/** Running vehicles first, then what is still to set up */
export const DIGITAL_GROUPS = ['addressed', 'unaddressed', 'ready'] as const;

export type DigitalGroupId = (typeof DIGITAL_GROUPS)[number];

/** A vehicle the user has at home, as the digital roster shows it */
export interface DigitalVehicle {
  /** The owned rolling stock */
  id: string;
  collectionItemId: string;
  railwayModelId: string;
  /** Null when the vehicle has no DCC support that we know of; it can still get a decoder */
  group: DigitalGroupId | null;
  kind: VehicleKind;
  title: string;
  /** Description of the model, when the title doesn't already show it */
  description: string | null;
  company: string | null;
  /** The class of the real vehicle */
  prototype: string | null;
  scale: Scale | null;
  epoch: string | null;
  address: number | null;
  /** Null as well when the vehicle came with a decoder and nobody knows which one */
  decoderId: string | null;
  /** The decoder, or what is known about the DCC support when there is none on record */
  equipment: string | null;
  dccInterface: DccInterface | null;
  /** False when the decoder came with the model, so it is not one the user has to buy */
  usesStock: boolean;
  /** Whether its decoder was taken from the stock */
  fromStock: boolean;
}

export interface DigitalGroup {
  id: DigitalGroupId;
  vehicles: DigitalVehicle[];
}

export type DigitalSortKey = 'address' | 'title' | 'company' | 'equipment';

export type DigitalSort = Sort<DigitalSortKey>;

function decoderTypeLabel(type: DecoderType): string | null {
  switch (type) {
    case 'SOUND':
      return m.dcc_management_type_sound();
    case 'FUNCTION':
      return m.dcc_management_type_function();
    case 'MULTI_PROTOCOL':
      return m.dcc_management_type_multi_protocol();
    default:
      return null;
  }
}

export function decoderTypeOptions(): SelectOption[] {
  const types: DecoderType[] = ['PLAIN', 'SOUND', 'FUNCTION', 'MULTI_PROTOCOL'];
  return types.map((type) => ({
    value: type,
    label: decoderTypeLabel(type) ?? m.decoder_type_plain()
  }));
}

/** Their names are the same in every language. Next18 is a connector, not a protocol. */
export const PROTOCOL_OPTIONS = [
  { value: 'DCC', label: 'DCC' },
  { value: 'MFX', label: 'mfx' },
  { value: 'MOTOROLA', label: 'Motorola' },
  { value: 'SELECTRIX', label: 'Selectrix' },
  { value: 'FMZ', label: 'FMZ' }
] as const satisfies { value: DigitalProtocol; label: string }[];

export function decoderLabel(manufacturer: string, productCode: string, type: DecoderType): string {
  return [`${manufacturer} ${productCode}`, decoderTypeLabel(type)].filter(Boolean).join(' · ');
}

export function interfaceLabel(value: DccInterface | null | undefined): string | null {
  return (
    getDccInterfaceOptions().find((option) => option.id !== '' && option.id === value)?.label ??
    null
  );
}

function isFactoryFitted(control: Control | null | undefined): boolean {
  return control === 'DCC_FITTED' || control === 'DCC_SOUND';
}

/** What is known about the DCC support of a model as it was sold */
function factoryEquipment({ control, dcc_interface }: InstallableRollingStockView): string | null {
  return [controlLabel(control), interfaceLabel(dcc_interface)].filter(Boolean).join(' · ') || null;
}

function groupOf(vehicle: InstallableRollingStockView): DigitalGroupId | null {
  switch (vehicle.control) {
    case 'DCC_FITTED':
    case 'DCC_SOUND':
      return 'unaddressed';
    case 'DCC_READY':
      return 'ready';
    default:
      return null;
  }
}

/** Joins the vehicles on the roster with the ones that could still get a decoder */
export function toDigitalVehicles(
  roster: DigitalRollingStockView[],
  installable: InstallableRollingStockView[]
): DigitalVehicle[] {
  const addressed = roster.map((view): DigitalVehicle => {
    const model = installable.find(
      (other) => other.owned_rolling_stock_id === view.owned_rolling_stock_id
    );
    return {
      ...describe(view),
      group: view.dcc_address === null ? 'unaddressed' : 'addressed',
      address: view.dcc_address ?? null,
      decoderId: view.decoder?.id ?? null,
      equipment: view.decoder
        ? decoderLabel(
            view.decoder.manufacturer,
            view.decoder.product_code,
            view.decoder.decoder_type
          )
        : model
          ? factoryEquipment(model)
          : null,
      dccInterface: model?.dcc_interface ?? null,
      usesStock: !isFactoryFitted(model?.control),
      fromStock: view.decoder_from_stock
    };
  });
  const others = installable
    .filter((view) => !view.has_decoder)
    .map((view): DigitalVehicle => ({
      ...describe(view),
      group: groupOf(view),
      address: null,
      decoderId: null,
      equipment: factoryEquipment(view),
      dccInterface: view.dcc_interface ?? null,
      usesStock: !isFactoryFitted(view.control),
      fromStock: false
    }));
  return [...addressed, ...others];
}

function describe(view: DigitalRollingStockView | InstallableRollingStockView) {
  const name = vehicleName(view.series_code, view.road_number);
  return {
    id: view.owned_rolling_stock_id,
    collectionItemId: view.collection_item_id,
    railwayModelId: view.railway_model_id,
    kind: vehicleKind(view.category),
    title: name ?? view.description ?? view.railway_company_name ?? '—',
    description: name ? (view.description ?? null) : null,
    company: view.railway_company_name ?? null,
    prototype: view.series_code ?? null,
    scale: view.scale ?? null,
    epoch: view.epoch ?? null
  };
}

/** Looks for the text in everything the roster shows about a vehicle */
export function matchesQuery(vehicle: DigitalVehicle, query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return [
    vehicle.address,
    vehicle.title,
    vehicle.description,
    vehicle.company,
    vehicle.equipment
  ].some((value) => value !== null && String(value).toLowerCase().includes(q));
}

/** Sorts the vehicles of each group; those with equal values by title. Empty groups are left out. */
export function groupVehicles(vehicles: DigitalVehicle[], sort: DigitalSort): DigitalGroup[] {
  const sorted = sortedBy(
    vehicles,
    sort.descending,
    (vehicle) => vehicle[sort.key],
    (vehicle) => vehicle.title
  );
  return DIGITAL_GROUPS.map((id) => ({
    id,
    vehicles: sorted.filter((vehicle) => vehicle.group === id)
  })).filter((group) => group.vehicles.length > 0);
}

/** The other vehicle that answers to the address, if any */
export function findAddressOwner(
  vehicles: DigitalVehicle[],
  address: number | null,
  exceptId: string | null
): DigitalVehicle | null {
  if (address === null) return null;
  return vehicles.find((other) => other.address === address && other.id !== exceptId) ?? null;
}

export function groupTitle(id: DigitalGroupId): string {
  switch (id) {
    case 'addressed':
      return m.dcc_management_group_addressed();
    case 'unaddressed':
      return m.dcc_management_group_unaddressed();
    case 'ready':
      return m.dcc_management_group_ready();
  }
}
