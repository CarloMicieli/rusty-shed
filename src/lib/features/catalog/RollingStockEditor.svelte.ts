import type { RailwayModel, RollingStock } from '#lib/types/railway-model.ts';
import type {
  Control,
  DccInterface,
  RollingStockView,
  UpdateRollingStockPrototypeArgs_Deserialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type { RollingStockUnitSpecsFormState } from './components/rolling-stock-unit-specs-form-state';
import { flagToBoolean } from './utils/feature-flag';
import * as service from './services/RollingStockService';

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

function toFormState(view: RollingStockView): RsFormState {
  const specs = view.technicalSpecifications;
  return {
    railwayCompanyId: view.railway.railwayCompanyId,
    prototypeId: view.prototypeId,
    liveryId: view.liveryId ?? null,
    roadNumber: view.roadNumber ?? '',
    depot: view.depot ?? '',
    flywheelFitted: flagToBoolean(specs?.flywheel_fitted),
    sprungBuffers: flagToBoolean(specs?.sprung_buffers),
    bodyShell: specs?.body_shell ?? '',
    chassis: specs?.chassis ?? '',
    interiorLights: specs?.interior_lights ?? '',
    lights: specs?.lights ?? '',
    minimumRadius: specs?.minimum_radius ? String(specs.minimum_radius) : '',
    dccInterface: view.dccInterface ?? '',
    control: view.control ?? '',
    couplingSocket: specs?.coupling?.socket ?? '',
    closeCouplers: flagToBoolean(specs?.coupling?.close_couplers),
    digitalShunting: flagToBoolean(specs?.coupling?.digital_shunting),
    category: view.category,
    subcategory: view.rollingStockType ?? null,
    serviceLevel: view.serviceLevel ?? null,
    ownValues: view.ownValues,
    isDummy: view.isDummy
  };
}

const UNCHANGED: SafeResult<null> = { ok: true, data: null };

/**
 * The vehicles of the model on the page, to change them in place.
 *
 * A change is made to a vehicle only when its form is loaded: most commands replace all the
 * specifications, so without the others they would be cleared. The page is asked to load the model
 * again once a change is saved.
 */
export class RollingStockEditor {
  /** What each vehicle has, by its id. Without it the vehicle can only be read. */
  readonly formState = new SvelteMap<string, RsFormState>();
  readonly specLoaded = new SvelteSet<string>();

  #loadFailed = $state(false);
  #request = 0;
  /** The newest load of each vehicle, which is the one to show */
  readonly #latestRequest: Record<string, number> = {};
  readonly #getModel: () => RailwayModel;
  readonly #onModelUpdated: () => Promise<void> | void;

  constructor(getModel: () => RailwayModel, onModelUpdated: () => Promise<void> | void) {
    this.#getModel = getModel;
    this.#onModelUpdated = onModelUpdated;
  }

  /** Whether the last attempt to load failed, so some vehicles can't be edited */
  get loadFailed(): boolean {
    return this.#loadFailed;
  }

  /** Loads what is missing; a vehicle that can't be read stays without a form */
  async loadSpecs(unitIds: string[]): Promise<void> {
    const missing = unitIds.filter((unitId) => !this.specLoaded.has(unitId));
    if (missing.length > 0) await this.#fetch(missing);
  }

  loadSpec(unitId: string): Promise<void> {
    return this.loadSpecs([unitId]);
  }

  async reloadSpec(unitId: string): Promise<void> {
    this.#forget(unitId);
    await this.loadSpec(unitId);
  }

  #forget(unitId: string): void {
    this.specLoaded.delete(unitId);
    this.formState.delete(unitId);
  }

  async #fetch(unitIds: string[]): Promise<void> {
    const request = ++this.#request;
    for (const unitId of unitIds) this.#latestRequest[unitId] = request;
    this.#loadFailed = false;
    const result = await logged(
      '[Catalog] Failed to load the specifications',
      service.getRollingStocks(this.#getModel().id)
    );
    const current = unitIds.filter((unitId) => this.#latestRequest[unitId] === request);
    if (!result.ok) {
      // Not an empty form: saving it would clear everything the vehicle has
      for (const unitId of current) this.#forget(unitId);
      if (current.length > 0) this.#loadFailed = true;
      return;
    }
    for (const unitId of current) {
      const view = result.data.find(({ id }) => id === unitId);
      this.formState.set(unitId, view ? toFormState(view) : getEmptyRsForm());
      this.specLoaded.add(unitId);
    }
  }

  /**
   * Makes the same change to each vehicle, one after the other. When one fails the others stay
   * as they are: the page is refreshed anyway, to show what was saved, and the change can be
   * repeated.
   */
  async #changeEach(
    unitIds: string | string[],
    change: (unitId: string, form: RsFormState) => Promise<SafeResult<null>>,
    refresh?: (changedIds: string[]) => Promise<void>
  ): Promise<SafeResult<null>> {
    const changed: string[] = [];
    let result = UNCHANGED;
    for (const unitId of [unitIds].flat()) {
      const form = this.formState.get(unitId);
      if (!form) continue;
      result = await logged('[Catalog] Failed to change a vehicle', change(unitId, form));
      if (!result.ok) break;
      changed.push(unitId);
    }
    if (changed.length > 0) {
      await refresh?.(changed);
      await this.#onModelUpdated();
    }
    return result;
  }

  async saveIdentification(
    unitId: string,
    field: 'roadNumber' | 'depot',
    value: string,
    unit: RollingStock
  ): Promise<SafeResult<null>> {
    const known = this.formState.get(unitId);
    const roadNumber =
      field === 'roadNumber' ? value || null : known?.roadNumber || unit.road_number || null;
    const depot = field === 'depot' ? value || null : known?.depot || unit.depot || null;

    const result = await logged(
      '[Catalog] Failed to change the number or the depot',
      service.updateIdentification({
        railwayModelId: this.#getModel().id,
        rollingStockId: unitId,
        roadNumber,
        depot
      })
    );
    if (!result.ok) return result;

    const form = this.formState.get(unitId);
    if (form) {
      this.formState.set(unitId, { ...form, roadNumber: roadNumber ?? '', depot: depot ?? '' });
    } else {
      // A load that started before the change would bring the old number back
      await this.loadSpecs(this.#getModel().rolling_stock.map(({ id }) => id));
    }
    await this.#onModelUpdated();
    return result;
  }

  /** Changes the prototype, the livery, or what differs from the prototype; null means as it */
  savePrototypeChanges(
    unitIds: string | string[],
    changes: PrototypeChanges | ((form: RsFormState) => PrototypeChanges)
  ): Promise<SafeResult<null>> {
    return this.#changeEach(
      unitIds,
      async (unitId, form) => {
        if (!form.prototypeId) return UNCHANGED;
        return service.updatePrototype({
          railwayModelId: this.#getModel().id,
          rollingStockId: unitId,
          prototypeId: form.prototypeId,
          liveryId: form.liveryId,
          ...form.ownValues,
          ...(typeof changes === 'function' ? changes(form) : changes)
        });
      },
      // The backend keeps only what does differ
      (changedIds) => this.#fetch(changedIds)
    );
  }

  /** Takes the length in the shown unit; rejects with an `InvalidInputError` when it is not one */
  async saveLength(unitId: string, rawValue: string): Promise<SafeResult<null>> {
    const unit = this.#getModel().rolling_stock.find(({ id }) => id === unitId);
    const lengthMillimeters = regionalManager.parseLength(rawValue, unit?.length_mm ?? null);
    // The command replaces the control and the interface too, so they have to be known
    return this.#changeEach(unitId, (_, form) =>
      service.updateLength({
        railwayModelId: this.#getModel().id,
        rollingStockId: unitId,
        control: (form.control || null) as Control | null,
        dccInterface: (form.dccInterface || null) as DccInterface | null,
        lengthMillimeters
      })
    );
  }

  saveSpec(
    unitIds: string | string[],
    field: SpecField,
    value: string | boolean | null
  ): Promise<SafeResult<null>> {
    return this.#changeEach(unitIds, async (unitId, current) => {
      const form = { ...current, [field]: value };
      const result = await service.updateSpecifications({
        railwayModelId: this.#getModel().id,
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
      if (result.ok) this.formState.set(unitId, form);
      return result;
    });
  }

  async deleteUnit(unitId: string): Promise<SafeResult<null>> {
    const result = await logged(
      '[Catalog] Failed to delete the vehicle',
      service.deleteRollingStock(this.#getModel().id, unitId)
    );
    if (result.ok) await this.#onModelUpdated();
    return result;
  }
}
