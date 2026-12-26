import type { RailwayModel } from '#lib/types/railway-model.ts';
import type {
  Control,
  DccInterface,
  FeatureFlag,
  RollingStockView,
  UpdateRollingStockPrototypeArgs_Deserialize
} from '#lib/bindings.ts';
import { commands } from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { RollingStockUnitSpecsFormState } from './components/rolling-stock-unit-specs-form-state';

export interface RsFormState extends RollingStockUnitSpecsFormState {
  isDummy: boolean | null;
}

/** What is changed at once from the page; the rest is in the specifications drawer */
export type SpecField =
  | 'control'
  | 'dccInterface'
  | 'couplingSocket'
  | 'closeCouplers'
  | 'digitalShunting'
  | 'minimumRadius'
  | 'bodyShell'
  | 'chassis';

/** The prototype of a rolling stock, and what the vehicle has of its own on top of it */
export type PrototypeChanges = Partial<
  Pick<
    UpdateRollingStockPrototypeArgs_Deserialize,
    'prototypeId' | 'liveryId' | 'rollingStockType' | 'serviceLevel' | 'friendlyName'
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
  let loadFailed = $state(false);

  /** Loads what is missing; a vehicle that can't be read stays without a form, so nothing edits it */
  async function loadSpecs(unitIds: string[]) {
    const missing = unitIds.filter((unitId) => !specLoaded.has(unitId));
    if (missing.length > 0) await fetchSpecs(missing);
  }

  const loadSpec = (unitId: string) => loadSpecs([unitId]);

  async function reloadSpec(unitId: string) {
    specLoaded.delete(unitId);
    formState.delete(unitId);
    await loadSpec(unitId);
  }

  async function fetchSpecs(unitIds: string[]) {
    loadFailed = false;
    try {
      const model = await commands.getRailwayModelById(getModel().id, getLocale());
      for (const unitId of unitIds) {
        const view = model?.rollingStock.find(({ id }) => id === unitId);
        formState.set(unitId, view ? toFormState(view) : getEmptyRsForm());
        specLoaded.add(unitId);
      }
    } catch (error) {
      // Not an empty form: saving it would clear everything the vehicle has
      console.error('[RollingStockEditor] Failed to load the specifications:', error);
      for (const unitId of unitIds) {
        specLoaded.delete(unitId);
        formState.delete(unitId);
      }
      loadFailed = true;
    }
  }

  /**
   * Makes the same change to each vehicle, one after the other. When one fails the others stay
   * as they are: the page is refreshed anyway, to show what was saved, and the change can be
   * repeated.
   */
  async function changeEach(
    unitIds: string | string[],
    change: (unitId: string, form: RsFormState) => Promise<void>,
    refresh?: (changedIds: string[]) => Promise<void>
  ) {
    const changed: string[] = [];
    try {
      for (const unitId of [unitIds].flat()) {
        const form = formState.get(unitId);
        if (!form) continue;
        await change(unitId, form);
        changed.push(unitId);
      }
    } finally {
      if (changed.length > 0) {
        await refresh?.(changed);
        await onModelUpdated();
      }
    }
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

  /** Changes the prototype, the livery, or what differs from the prototype; null means as it */
  async function savePrototypeChanges(
    unitIds: string | string[],
    changes: PrototypeChanges | ((form: RsFormState) => PrototypeChanges)
  ) {
    await changeEach(
      unitIds,
      async (unitId, form) => {
        if (!form.prototypeId) return;
        await commands.updateRollingStockPrototype({
          railwayModelId: getModel().id,
          rollingStockId: unitId,
          prototypeId: form.prototypeId,
          liveryId: form.liveryId,
          ...form.ownValues,
          ...(typeof changes === 'function' ? changes(form) : changes)
        });
      },
      // The backend keeps only what does differ
      fetchSpecs
    );
  }

  /** Takes the length in the shown unit; rejects with an `InvalidInputError` when it is not one */
  async function saveLength(unitId: string, rawValue: string) {
    const unit = getModel().rolling_stock.find(({ id }) => id === unitId);
    const lengthMillimeters = regionalManager.parseLength(rawValue, unit?.length_mm ?? null);
    const form = formState.get(unitId);
    // The command replaces the control and the interface too, so they have to be known
    if (!form) return;

    await commands.updateRollingStockDcc({
      railwayModelId: getModel().id,
      rollingStockId: unitId,
      control: (form.control || null) as Control | null,
      dccInterface: (form.dccInterface || null) as DccInterface | null,
      lengthMillimeters,
      lengthInches: null
    });

    await onModelUpdated();
  }

  async function saveSpec(
    unitIds: string | string[],
    field: SpecField,
    value: string | boolean | null
  ) {
    await changeEach(unitIds, async (unitId, current) => {
      const form = { ...current, [field]: value };

      await commands.updateRollingStockSpecifications({
        railwayModelId: getModel().id,
        rollingStockId: unitId,
        roadNumber: form.roadNumber || null,
        depot: form.depot || null,
        flywheelFitted: form.flywheelFitted,
        sprungBuffers: form.sprungBuffers,
        bodyShell: form.bodyShell || null,
        chassis: form.chassis || null,
        interiorLights: form.interiorLights || null,
        lights: form.lights || null,
        dccInterface: (form.dccInterface || null) as DccInterface | null,
        control: (form.control || null) as Control | null,
        couplingSocket: form.couplingSocket || null,
        closeCouplers: form.closeCouplers,
        digitalShunting: form.digitalShunting,
        isDummy: form.isDummy,
        minimumRadius: form.minimumRadius ? Number(form.minimumRadius) : null
      });

      formState.set(unitId, form);
    });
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
    /** Whether the last attempt to load failed, so some vehicles can't be edited */
    get loadFailed() {
      return loadFailed;
    },
    loadSpec,
    loadSpecs,
    reloadSpec,
    saveIdentification,
    saveSpec,
    saveLength,
    savePrototypeChanges,
    deleteUnit
  };
}

export type RollingStockEditor = ReturnType<typeof useRollingStockEditor>;
