import type {
  AddFormationElementArgs,
  AssignRollingStockToElementArgs,
  CreateTrainFormationArgs,
  FormationCandidateView,
  FormationCategoryView,
  FormationElementView,
  MatchRule,
  MissingModelView,
  PrototypeArgs,
  PrototypeView,
  RailwayCompany,
  RemovedElement,
  TrainFormationDetail,
  TrainFormationSummary,
  TrainFormationView,
  SetPlaceDetailsArgs,
  SourceContent,
  SetWagonLoadsArgs,
  UpdateTrainFormationArgs
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { hasTraction } from './domain/traction';
import * as service from './services/formations.service';

/**
 * The formations, and the one that is open.
 *
 * A change loads again what it affects once it is saved, and returns its result for the component
 * to show. The change is saved even when that load fails, which `error` and `detailError` tell.
 */
export class TrainFormationState {
  #summaries = $state.raw<TrainFormationSummary[] | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;

  #detail = $state.raw<TrainFormationDetail | null>(null);
  #detailError = $state.raw<NormalizedError | null>(null);
  #isDetailLoading = $state(false);
  #detailRequest = 0;
  #latestDetailLoad: Promise<void> = Promise.resolve();
  #lastMove = 0;

  #categories = $state.raw<FormationCategoryView[]>([]);

  #missing = $state.raw<MissingModelView[] | null>(null);
  #missingError = $state.raw<NormalizedError | null>(null);
  #isMissingLoading = $state(false);
  #missingRequest = 0;
  #prototypes = $state.raw<PrototypeView[] | null>(null);
  #prototypesError = $state.raw<NormalizedError | null>(null);
  #prototypesRequest = 0;

  /** Whether something pulls the train that is open */
  readonly hasTraction: boolean = $derived(hasTraction(this.#detail?.elements ?? []));

  get summaries(): TrainFormationSummary[] {
    return this.#summaries ?? [];
  }

  /** False until the first successful load, when an empty list doesn't mean no formations */
  get hasLoaded(): boolean {
    return this.#summaries !== null;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get detail(): TrainFormationDetail | null {
    return this.#detail;
  }

  /** Why the formation could not be read the last time, even when an older answer is shown */
  get detailError(): NormalizedError | null {
    return this.#detailError;
  }

  get isDetailLoading(): boolean {
    return this.#isDetailLoading;
  }

  /** Whether the formation doesn't exist, such as after going back to a deleted one */
  get isDetailMissing(): boolean {
    return this.#detail === null && this.#detailError?.kind === 'not_found';
  }

  /** What the places without a model ask for, the most wanted first; null until it is read */
  get missing(): MissingModelView[] | null {
    return this.#missing;
  }

  get missingError(): NormalizedError | null {
    return this.#missingError;
  }

  get isMissingLoading(): boolean {
    return this.#isMissingLoading;
  }

  get categories(): FormationCategoryView[] {
    return this.#categories;
  }

  /** Null until the first successful load */
  get prototypes(): PrototypeView[] | null {
    return this.#prototypes;
  }

  get prototypesError(): NormalizedError | null {
    return this.#prototypesError;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    const result = await logged('[Formations] Failed to load', service.getTrainFormations());
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (result.ok) this.#summaries = result.data;
  }

  /** Resolves once the newest load has ended, as callers read the formation afterwards */
  loadDetail(id: string): Promise<void> {
    if (this.#detail?.id !== id) {
      this.#detail = null;
      this.#detailError = null;
    }
    this.#latestDetailLoad = this.#loadDetail(id, ++this.#detailRequest);
    return this.#latestDetailLoad;
  }

  async #loadDetail(id: string, request: number): Promise<void> {
    this.#isDetailLoading = true;
    const result = await logged(
      '[Formations] Failed to load the formation',
      service.getTrainFormation(id)
    );
    if (request !== this.#detailRequest) return this.#latestDetailLoad;

    this.#isDetailLoading = false;
    this.#detailError = result.ok ? null : result.error;
    if (result.ok) this.#detail = result.data;
  }

  /** Returns the id of the new formation */
  async create(args: CreateTrainFormationArgs): Promise<SafeResult<string>> {
    const result = await logged(
      '[Formations] Failed to create the formation',
      service.createTrainFormation(args)
    );
    if (!result.ok) return result;
    await this.#reloadList();
    return { ok: true, data: result.data.id };
  }

  async update(id: string, args: UpdateTrainFormationArgs): Promise<SafeResult<unknown>> {
    const result = await logged(
      '[Formations] Failed to update the formation',
      service.updateTrainFormation(id, args)
    );
    if (result.ok) {
      await Promise.all([
        this.#reloadList(),
        this.#detail?.id === id ? this.loadDetail(id) : undefined
      ]);
    }
    return result;
  }

  /** Copies a formation; its models are in both formations when they are kept */
  async duplicate(id: string, withModels: boolean): Promise<SafeResult<TrainFormationView>> {
    const result = await logged(
      '[Formations] Failed to duplicate the formation',
      service.duplicateTrainFormation(id, { with_models: withModels })
    );
    if (result.ok) await this.#reloadList();
    return result;
  }

  async delete(id: string): Promise<SafeResult<null>> {
    const result = await logged(
      '[Formations] Failed to delete the formation',
      service.deleteTrainFormation(id)
    );
    if (result.ok) {
      if (this.#detail?.id === id) {
        this.#cancelDetailLoad();
        this.#detail = null;
        this.#detailError = null;
      }
      await this.#reloadList();
    }
    return result;
  }

  /** Adds one or more places, and returns them in their order */
  addElement(
    formationId: string,
    args: AddFormationElementArgs
  ): Promise<SafeResult<FormationElementView[]>> {
    return this.#thenLoadDetail('add the vehicles', service.addFormationElement(formationId, args));
  }

  /** Returns what `restoreElement` needs to undo it */
  removeElement(elementId: string): Promise<SafeResult<RemovedElement>> {
    return this.#thenLoadDetail('remove the vehicle', service.removeFormationElement(elementId));
  }

  /** Puts a vehicle back where it was, with its model and its details */
  restoreElement(removed: RemovedElement): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail('restore the vehicle', service.restoreFormationElement(removed));
  }

  /** A null vehicle leaves the place without a model */
  assignRollingStock(
    elementId: string,
    args: AssignRollingStockToElementArgs
  ): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail(
      'assign the model',
      service.assignRollingStockToElement(elementId, args)
    );
  }

  /** Assigns a vehicle and frees the places it has in the other formations */
  moveRollingStock(elementId: string, vehicleId: string): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail(
      'move the model',
      service.moveRollingStockToElement(elementId, { owned_rolling_stock_id: vehicleId })
    );
  }

  /** The models that a place can have, compared with what it asks for */
  loadCandidates(elementId: string): Promise<SafeResult<FormationCandidateView[]>> {
    return logged(
      '[Formations] Failed to compare the models',
      service.getFormationCandidates(elementId)
    );
  }

  setMatchRule(elementId: string, rule: MatchRule): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail(
      'change what the place accepts',
      service.setMatchRule(elementId, { match_rule: rule })
    );
  }

  setPlaceDetails(elementId: string, args: SetPlaceDetailsArgs): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail(
      'change the details of the place',
      service.setPlaceDetails(elementId, args)
    );
  }

  setWagonLoads(elementId: string, args: SetWagonLoadsArgs): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail(
      'change the loads of the wagon',
      service.setWagonLoads(elementId, args)
    );
  }

  setTractionOverride(elementId: string, override: number): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail(
      'change the traction',
      service.setTractionOverride(elementId, { traction_override: override })
    );
  }

  addSource(formationId: string, args: SourceContent): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail('add the source', service.addFormationSource(formationId, args));
  }

  updateSource(id: string, args: SourceContent): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail('change the source', service.updateFormationSource(id, args));
  }

  deleteSource(id: string): Promise<SafeResult<unknown>> {
    return this.#thenLoadDetail('delete the source', service.deleteFormationSource(id));
  }

  /** Shows the page that a source links to in the browser */
  openSource(id: string): Promise<SafeResult<null>> {
    return logged('[Formations] Failed to open the source', service.openFormationSource(id));
  }

  /** Shows the new order at once, and the saved one again when it is refused */
  async reorderElements(
    formationId: string,
    elements: FormationElementView[]
  ): Promise<SafeResult<unknown>> {
    if (this.#detail?.id === formationId) {
      // An answer from before the move has the old order
      this.#cancelDetailLoad();
      this.#detail = { ...this.#detail, elements };
    }
    const move = ++this.#lastMove;
    const result = await logged(
      '[Formations] Failed to move the vehicle',
      service.reorderFormationElements(formationId, { element_ids: elements.map(({ id }) => id) })
    );
    // A newer move has the whole order, and loads it again itself
    if (move === this.#lastMove) await this.#reloadDetail();
    return result;
  }

  async loadMissing(): Promise<void> {
    const request = ++this.#missingRequest;
    this.#isMissingLoading = true;
    const result = await logged(
      '[Formations] Failed to load the missing models',
      service.getMissingModels()
    );
    if (request !== this.#missingRequest) return;

    this.#isMissingLoading = false;
    this.#missingError = result.ok ? null : result.error;
    if (result.ok) this.#missing = result.data;
  }

  /** The forms work without the categories, so a failure is only logged */
  async loadCategories(): Promise<void> {
    const result = await logged(
      '[Formations] Failed to load the categories',
      service.getFormationCategories()
    );
    if (result.ok) this.#categories = result.data;
  }

  async createCategory(name: string): Promise<SafeResult<FormationCategoryView>> {
    const result = await logged(
      '[Formations] Failed to create the category',
      service.createFormationCategory({ name })
    );
    if (result.ok) await this.loadCategories();
    return result;
  }

  /** The formations that have the category show its new name */
  async renameCategory(id: string, name: string): Promise<SafeResult<unknown>> {
    const result = await logged(
      '[Formations] Failed to rename the category',
      service.renameFormationCategory(id, { name })
    );
    if (result.ok) {
      await Promise.all([this.loadCategories(), this.#reloadList(), this.#reloadDetail()]);
    }
    return result;
  }

  /** Refused while a formation has the category */
  async deleteCategory(id: string): Promise<SafeResult<unknown>> {
    const result = await logged(
      '[Formations] Failed to delete the category',
      service.deleteFormationCategory(id)
    );
    if (result.ok) await this.loadCategories();
    return result;
  }

  async loadPrototypes(): Promise<void> {
    const request = ++this.#prototypesRequest;
    const result = await logged(
      '[Formations] Failed to load the prototypes',
      service.getPrototypes()
    );
    if (request !== this.#prototypesRequest) return;

    this.#prototypesError = result.ok ? null : result.error;
    if (result.ok) this.#prototypes = result.data;
  }

  createPrototype(args: PrototypeArgs): Promise<SafeResult<PrototypeView>> {
    return logged('[Formations] Failed to create the prototype', service.createPrototype(args));
  }

  /** The companies that a new prototype can have */
  loadCompanies(): Promise<SafeResult<RailwayCompany[]>> {
    return logged(
      '[Formations] Failed to load the railway companies',
      service.getRailwayCompanies()
    );
  }

  /** The page of one formation never shows the list, so it doesn't load it either */
  async #reloadList(): Promise<void> {
    if (this.#summaries) await this.load();
  }

  async #reloadDetail(): Promise<void> {
    if (this.#detail) await this.loadDetail(this.#detail.id);
  }

  #cancelDetailLoad(): void {
    this.#detailRequest += 1;
    this.#latestDetailLoad = Promise.resolve();
    this.#isDetailLoading = false;
  }

  async #thenLoadDetail<T>(action: string, change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged(`[Formations] Failed to ${action}`, change);
    if (result.ok) await this.#reloadDetail();
    return result;
  }
}
