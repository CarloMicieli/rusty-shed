/**
 * Train Formation feature state — Svelte 5 reactive class.
 *
 * Manages the list of formations and the currently active detail view.
 * All mutations go through the service layer and update local state
 * optimistically where possible.
 */

import { toaster } from '#lib/toaster.ts';
import * as m from '#lib/paraglide/messages.js';
import type {
  TrainFormationSummary,
  TrainFormationDetail,
  FormationElementView,
  FormationCategoryView,
  PrototypeView,
  CreateTrainFormationArgs,
  UpdateTrainFormationArgs,
  AddFormationElementArgs,
  ReorderFormationElementsArgs,
  AssignRollingStockToElementArgs,
  SetTractionOverrideArgs,
  PrototypeArgs
} from '#lib/bindings.ts';
import { getErrorMessage, isNotFoundError } from '#lib/services/index.ts';
import * as svc from './services/formations.service.js';
import { hasTraction } from './domain/traction.js';

export class TrainFormationState {
  /** Null until the first successful load, when an empty list doesn't mean no formations */
  #summaries = $state.raw<TrainFormationSummary[] | null>(null);
  #error = $state<string | null>(null);
  #detail = $state.raw<TrainFormationDetail | null>(null);
  #detailError = $state<string | null>(null);
  #isDetailMissing = $state(false);
  /** The formation on screen, which a slower answer about another one must not replace */
  #activeId: string | null = null;
  #categories = $state<FormationCategoryView[]>([]);
  #prototypes = $state.raw<PrototypeView[]>([]);
  #isPrototypesLoading = $state(false);

  // ── Derived ──────────────────────────────────────────────────────────────

  get summaries(): TrainFormationSummary[] {
    return this.#summaries ?? [];
  }

  get detail(): TrainFormationDetail | null {
    return this.#detail;
  }

  get categories(): FormationCategoryView[] {
    return this.#categories;
  }

  get prototypes(): PrototypeView[] {
    return this.#prototypes;
  }

  get hasLoaded(): boolean {
    return this.#summaries !== null;
  }

  get error(): string | null {
    return this.#error;
  }

  get detailError(): string | null {
    return this.#detailError;
  }

  /** Whether the formation doesn't exist, such as after going back to a deleted one */
  get isDetailMissing(): boolean {
    return this.#isDetailMissing;
  }

  get isPrototypesLoading(): boolean {
    return this.#isPrototypesLoading;
  }

  /** Whether the current detail view has at least one traction slot. */
  hasTraction = $derived(hasTraction(this.#detail?.elements ?? []));

  // ── List operations ───────────────────────────────────────────────────────

  async load(): Promise<void> {
    this.#error = null;
    const result = await svc.getTrainFormations();
    if (result.ok) {
      this.#summaries = result.data;
    } else {
      this.#error = getErrorMessage(result.error);
    }
  }

  async create(args: CreateTrainFormationArgs): Promise<string | null> {
    const result = await svc.createTrainFormation(args);
    if (result.ok) {
      await this.load();
      return result.data.id;
    }
    toaster.error(getErrorMessage(result.error));
    return null;
  }

  async update(id: string, args: UpdateTrainFormationArgs): Promise<boolean> {
    const result = await svc.updateTrainFormation(id, args);
    if (result.ok) {
      await this.load();
      if (this.#detail?.id === id) {
        await this.loadDetail(id);
      }
      return true;
    }
    toaster.error(getErrorMessage(result.error));
    return false;
  }

  async delete(id: string): Promise<boolean> {
    const result = await svc.deleteTrainFormation(id);
    if (result.ok) {
      this.#summaries = this.summaries.filter((s) => s.id !== id);
      if (this.#detail?.id === id) {
        this.#detail = null;
      }
      return true;
    }
    toaster.error(getErrorMessage(result.error));
    return false;
  }

  // ── Detail operations ─────────────────────────────────────────────────────

  async loadDetail(id: string): Promise<void> {
    this.#activeId = id;
    this.#detailError = null;
    this.#isDetailMissing = false;
    if (this.#detail?.id !== id) this.#detail = null;
    const result = await svc.getTrainFormation(id);
    if (this.#activeId !== id) return;
    if (result.ok) {
      this.#detail = result.data;
    } else if (this.#detail) {
      // Keep what is on screen when only refreshing it failed
      toaster.error(getErrorMessage(result.error));
    } else {
      this.#isDetailMissing = isNotFoundError(result.error);
      this.#detailError = getErrorMessage(result.error);
    }
  }

  // ── Element operations ────────────────────────────────────────────────────

  async addElement(formationId: string, args: AddFormationElementArgs): Promise<boolean> {
    const result = await svc.addFormationElement(formationId, args);
    if (result.ok) {
      if (this.#detail?.id === formationId) {
        await this.loadDetail(formationId);
      }
      return true;
    }
    toaster.error(getErrorMessage(result.error));
    return false;
  }

  async removeElement(elementId: string): Promise<boolean> {
    const result = await svc.removeFormationElement(elementId);
    if (result.ok) {
      if (this.#detail) {
        this.#detail = {
          ...this.#detail,
          elements: this.#detail.elements.filter((e) => e.id !== elementId)
        };
        toaster.success(m.formations_element_removed());
      }
      return true;
    }
    toaster.error(getErrorMessage(result.error));
    return false;
  }

  async reorderElements(
    formationId: string,
    orderedElements: FormationElementView[]
  ): Promise<void> {
    // Apply optimistic local state
    if (this.#detail?.id === formationId) {
      this.#detail = { ...this.#detail, elements: orderedElements };
    }

    const args: ReorderFormationElementsArgs = {
      element_ids: orderedElements.map((e) => e.id)
    };
    const result = await svc.reorderFormationElements(formationId, args);
    if (!result.ok) {
      // Revert by reloading
      await this.loadDetail(formationId);
      toaster.error(getErrorMessage(result.error));
    }
  }

  // ── Category operations ───────────────────────────────────────────────────

  async loadCategories(): Promise<void> {
    const result = await svc.getFormationCategories();
    if (result.ok) {
      this.#categories = result.data;
    }
  }

  async createCategory(name: string): Promise<FormationCategoryView | null> {
    const result = await svc.createFormationCategory({ name });
    if (result.ok) {
      this.#categories = [...this.#categories, result.data];
      return result.data;
    }
    toaster.error(getErrorMessage(result.error));
    return null;
  }

  // ── Prototypes ────────────────────────────────────────────────────────────

  async loadPrototypes(): Promise<void> {
    this.#isPrototypesLoading = true;
    const result = await svc.getPrototypes();
    this.#isPrototypesLoading = false;
    if (result.ok) {
      this.#prototypes = result.data;
    } else {
      toaster.error(getErrorMessage(result.error));
    }
  }

  async createPrototype(args: PrototypeArgs): Promise<PrototypeView | null> {
    const result = await svc.createPrototype(args);
    if (result.ok) {
      return result.data;
    }
    toaster.error(getErrorMessage(result.error));
    return null;
  }

  // ── Ownership ─────────────────────────────────────────────────────────────

  async assignRollingStock(
    elementId: string,
    args: AssignRollingStockToElementArgs
  ): Promise<boolean> {
    const result = await svc.assignRollingStockToElement(elementId, args);
    if (result.ok) {
      if (this.#detail) {
        this.#detail = {
          ...this.#detail,
          elements: this.#detail.elements.map((e) => (e.id === elementId ? result.data : e))
        };
      }
      return true;
    }
    toaster.error(getErrorMessage(result.error));
    return false;
  }

  // ── Traction override ─────────────────────────────────────────────────────

  async setTractionOverride(elementId: string, override: number): Promise<void> {
    const args: SetTractionOverrideArgs = { traction_override: override };
    const result = await svc.setTractionOverride(elementId, args);
    if (result.ok && this.#detail) {
      this.#detail = {
        ...this.#detail,
        elements: this.#detail.elements.map((e) => (e.id === elementId ? result.data : e))
      };
    } else if (!result.ok) {
      toaster.error(getErrorMessage(result.error));
    }
  }
}
