import type { RailwayModel } from '$lib/types/railway-model';
import type {
  FeatureFlag,
  RollingStockView,
  UpdateRollingStockPrototypeArgs_Deserialize
} from '$lib/bindings';
import { commands } from '$lib/bindings';
import { getLocale } from '$lib/paraglide/runtime.js';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { RollingStockUnitSpecsFormState } from './components/rolling-stock-unit-specs-form-state';

export interface RsFormState extends RollingStockUnitSpecsFormState {
  isDummy: boolean | null;
}

/** What a rolling stock has of its own on top of the prototype */
export type PrototypeChanges = Partial<
  Pick<
    UpdateRollingStockPrototypeArgs_Deserialize,
    'liveryId' | 'rollingStockType' | 'serviceLevel' | 'friendlyName'
  >
>;

function getEmptyRsForm(): RsFormState {
  return {
    railwayCompanyId: '',
    prototypeId: '',
    liveryId: null,
    roadNumber: '',
    depot: '',
    flywheelFitted: null,
    sprungBuffers: null,
    bodyShell: '',
    chassis: '',
    interiorLights: '',
    lights: '',
    minimumRadius: '',
    dccInterface: '',
    control: '',
    couplingSocket: '',
    closeCouplers: null,
    digitalShunting: null,
    category: null,
    subcategory: null,
    serviceLevel: null,
    ownValues: { rollingStockType: null, serviceLevel: null, friendlyName: null },
    isDummy: null
  };
}

function flagToBool(flag: FeatureFlag | null | undefined): boolean | null {
  if (flag === 'YES') return true;
  if (flag === 'NO') return false;
  return null;
}

function toFormState(view: RollingStockView): RsFormState {
  const specs = view.technicalSpecifications;
  return {
    railwayCompanyId: view.railway.railwayCompanyId,
    prototypeId: view.prototypeId,
    liveryId: view.liveryId ?? null,
    roadNumber: view.roadNumber ?? '',
    depot: view.depot ?? '',
    flywheelFitted: flagToBool(specs?.flywheel_fitted),
    sprungBuffers: flagToBool(specs?.sprung_buffers),
    bodyShell: specs?.body_shell ?? '',
    chassis: specs?.chassis ?? '',
    interiorLights: specs?.interior_lights ?? '',
    lights: specs?.lights ?? '',
    minimumRadius: specs?.minimum_radius ? String(specs.minimum_radius) : '',
    dccInterface: view.dccInterface ?? '',
    control: view.control ?? '',
    couplingSocket: specs?.coupling?.socket ?? '',
    closeCouplers: flagToBool(specs?.coupling?.close_couplers),
    digitalShunting: flagToBool(specs?.coupling?.digital_shunting),
    category: view.category,
    subcategory: view.rollingStockType ?? null,
    serviceLevel: view.serviceLevel ?? null,
    ownValues: view.ownValues,
    isDummy: view.isDummy
  };
}

/**
 * Runes-based controller for rolling stock editing state.
 * All reactive state lives here; the parent component simply reads the
 * exported Map/Set references and calls the async save functions.
 */
export function useRollingStockEditor(
  getModel: () => RailwayModel,
  onModelUpdated: () => Promise<void> | void
) {
  const formState = new SvelteMap<string, RsFormState>();
  const specLoaded = new SvelteSet<string>();

  async function reloadSpec(unitId: string) {
    specLoaded.delete(unitId);
    formState.delete(unitId);
    await loadSpec(unitId);
  }

  async function loadSpec(unitId: string) {
    if (specLoaded.has(unitId)) return;
    await fetchSpec(unitId);
  }

  async function fetchSpec(unitId: string) {
    let form = getEmptyRsForm();
    try {
      const model = await commands.getRailwayModelById(getModel().id, getLocale());
      const view = model?.rollingStock.find(({ id }) => id === unitId);
      if (view) form = toFormState(view);
    } catch (error) {
      console.error('[RollingStockEditor] Failed to load the specifications:', error);
    }
    formState.set(unitId, form);
    specLoaded.add(unitId);
  }

  async function saveIdentification(
    unitId: string,
    field: 'roadNumber' | 'depot',
    value: string,
    unit: RailwayModel['rolling_stock'][0]
  ) {
    const form = formState.get(unitId) ?? getEmptyRsForm();
    const roadNumber =
      field === 'roadNumber' ? value || null : form.roadNumber || unit.road_number || null;
    const depot = field === 'depot' ? value || null : form.depot || unit.depot || null;

    await commands.updateRollingStockIdentification({
      railwayModelId: getModel().id,
      rollingStockId: unitId,
      roadNumber,
      depot
    });

    formState.set(unitId, { ...form, roadNumber: roadNumber ?? '', depot: depot ?? '' });

    await onModelUpdated();
  }

  /** Changes the livery, or what differs from the prototype; null means as the prototype */
  async function savePrototypeChanges(unitId: string, changes: PrototypeChanges) {
    const form = formState.get(unitId);
    if (!form?.prototypeId) return;

    await commands.updateRollingStockPrototype({
      railwayModelId: getModel().id,
      rollingStockId: unitId,
      prototypeId: form.prototypeId,
      liveryId: form.liveryId,
      ...form.ownValues,
      ...changes
    });

    // The backend keeps only what does differ
    await fetchSpec(unitId);
    await onModelUpdated();
  }

  async function saveLength(unitId: string, rawValue: string) {
    const model = getModel();
    const form = formState.get(unitId);
    const trimmed = rawValue.trim();
    const lengthMm = trimmed ? parseFloat(trimmed) : null;

    await commands.updateRollingStockDcc({
      railwayModelId: model.id,
      rollingStockId: unitId,
      control: (form?.control || null) as Parameters<
        typeof commands.updateRollingStockDcc
      >[0]['control'],
      dccInterface: (form?.dccInterface || null) as Parameters<
        typeof commands.updateRollingStockDcc
      >[0]['dccInterface'],
      lengthMillimeters: Number.isFinite(lengthMm) ? lengthMm : null,
      lengthInches: null
    });

    await onModelUpdated();
  }

  async function saveBoolSpec(
    unitId: string,
    field: 'closeCouplers' | 'digitalShunting',
    value: boolean | null
  ) {
    const model = getModel();
    const form = formState.get(unitId);
    if (!form) return;

    form[field] = value;

    await commands.updateRollingStockSpecifications({
      railwayModelId: model.id,
      rollingStockId: unitId,
      roadNumber: form.roadNumber || null,
      depot: form.depot || null,
      flywheelFitted: form.flywheelFitted,
      sprungBuffers: form.sprungBuffers,
      bodyShell: form.bodyShell || null,
      chassis: form.chassis || null,
      interiorLights: form.interiorLights || null,
      lights: form.lights || null,
      dccInterface: (form.dccInterface || null) as Parameters<
        typeof commands.updateRollingStockSpecifications
      >[0]['dccInterface'],
      control: (form.control || null) as Parameters<
        typeof commands.updateRollingStockSpecifications
      >[0]['control'],
      couplingSocket: form.couplingSocket || null,
      closeCouplers: form.closeCouplers,
      digitalShunting: form.digitalShunting,
      isDummy: form.isDummy,
      minimumRadius: form.minimumRadius ? Number(form.minimumRadius) : null
    });

    await onModelUpdated();
  }

  async function saveSpec(unitId: string, field: string, value: string) {
    const model = getModel();
    const form = formState.get(unitId);
    if (!form) return;

    (form as unknown as Record<string, string | boolean | null>)[field] = value;

    await commands.updateRollingStockSpecifications({
      railwayModelId: model.id,
      rollingStockId: unitId,
      roadNumber: form.roadNumber || null,
      depot: form.depot || null,
      flywheelFitted: form.flywheelFitted,
      sprungBuffers: form.sprungBuffers,
      bodyShell: form.bodyShell || null,
      chassis: form.chassis || null,
      interiorLights: form.interiorLights || null,
      lights: form.lights || null,
      dccInterface: (form.dccInterface || null) as Parameters<
        typeof commands.updateRollingStockSpecifications
      >[0]['dccInterface'],
      control: (form.control || null) as Parameters<
        typeof commands.updateRollingStockSpecifications
      >[0]['control'],
      couplingSocket: form.couplingSocket || null,
      closeCouplers: form.closeCouplers,
      digitalShunting: form.digitalShunting,
      isDummy: form.isDummy,
      minimumRadius: form.minimumRadius ? Number(form.minimumRadius) : null
    });

    await onModelUpdated();
  }

  async function deleteUnit(unitId: string) {
    const model = getModel();
    await commands.deleteRollingStock({
      railwayModelId: model.id,
      rollingStockId: unitId
    });

    await onModelUpdated();
  }

  return {
    formState,
    specLoaded,
    loadSpec,
    reloadSpec,
    saveIdentification,
    saveSpec,
    saveLength,
    saveBoolSpec,
    savePrototypeChanges,
    deleteUnit
  };
}
