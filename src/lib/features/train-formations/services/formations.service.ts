/**
 * Formations service — typed wrappers around the tauri-specta bindings.
 *
 * Uses the `safeCmd` helper to convert tauri-specta command responses
 * to the application `SafeResult<T>` (`{ ok: true, data } | { ok: false, error }`).
 */

import { commands } from '#lib/bindings.ts';
import type {
  RailwayCompany,
  RemovedElement,
  TrainFormationSummary,
  TrainFormationDetail,
  TrainFormationView,
  FormationCandidateView,
  FormationElementView,
  PrototypeView,
  FormationCategoryView,
  FormationSource,
  MissingModelView,
  SourceContent,
  CreateTrainFormationArgs,
  UpdateTrainFormationArgs,
  AddFormationElementArgs,
  DuplicateTrainFormationArgs,
  RenameFormationCategoryArgs,
  ReorderFormationElementsArgs,
  AssignRollingStockToElementArgs,
  MoveRollingStockToElementArgs,
  SetMatchRuleArgs,
  SetPlaceDetailsArgs,
  SetTractionOverrideArgs,
  SetWagonLoadsArgs,
  PrototypeArgs,
  CreateFormationCategoryArgs
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/safe-cmd.ts';

// ── Train Formation commands ──────────────────────────────────────────────────

export async function getTrainFormations(): Promise<SafeResult<TrainFormationSummary[]>> {
  return safeCmd(() => commands.getTrainFormations());
}

export async function getTrainFormation(id: string): Promise<SafeResult<TrainFormationDetail>> {
  return safeCmd(() => commands.getTrainFormation(id, getLocale()));
}

export async function createTrainFormation(
  args: CreateTrainFormationArgs
): Promise<SafeResult<TrainFormationView>> {
  return safeCmd(() => commands.createTrainFormation(args));
}

export async function updateTrainFormation(
  id: string,
  args: UpdateTrainFormationArgs
): Promise<SafeResult<TrainFormationView>> {
  return safeCmd(() => commands.updateTrainFormation(id, args));
}

/** The copy gets a free name */
export async function duplicateTrainFormation(
  id: string,
  args: DuplicateTrainFormationArgs
): Promise<SafeResult<TrainFormationView>> {
  return safeCmd(() => commands.duplicateTrainFormation(id, args));
}

export async function deleteTrainFormation(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteTrainFormation(id));
}

// ── Formation element commands ────────────────────────────────────────────────

export async function addFormationElement(
  formationId: string,
  args: AddFormationElementArgs
): Promise<SafeResult<FormationElementView[]>> {
  return safeCmd(() => commands.addFormationElement(formationId, args, getLocale()));
}

/** Returns what `restoreFormationElement` needs to undo it */
export async function removeFormationElement(
  elementId: string
): Promise<SafeResult<RemovedElement>> {
  return safeCmd(() => commands.removeFormationElement(elementId));
}

export async function restoreFormationElement(
  removed: RemovedElement
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.restoreFormationElement(removed, getLocale()));
}

export async function reorderFormationElements(
  formationId: string,
  args: ReorderFormationElementsArgs
): Promise<SafeResult<TrainFormationDetail>> {
  return safeCmd(() => commands.reorderFormationElements(formationId, args, getLocale()));
}

export async function assignRollingStockToElement(
  elementId: string,
  args: AssignRollingStockToElementArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.assignRollingStockToElement(elementId, args, getLocale()));
}

/** Also frees the places that the vehicle has in the other formations */
export async function moveRollingStockToElement(
  elementId: string,
  args: MoveRollingStockToElementArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.moveRollingStockToElement(elementId, args, getLocale()));
}

/** The vehicles at home, compared with what the element asks for */
export async function getFormationCandidates(
  elementId: string
): Promise<SafeResult<FormationCandidateView[]>> {
  return safeCmd(() => commands.getFormationCandidates(elementId, getLocale()));
}

export async function setMatchRule(
  elementId: string,
  args: SetMatchRuleArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.setMatchRule(elementId, args, getLocale()));
}

export async function setPlaceDetails(
  elementId: string,
  args: SetPlaceDetailsArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.setPlaceDetails(elementId, args, getLocale()));
}

export async function setWagonLoads(
  elementId: string,
  args: SetWagonLoadsArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.setWagonLoads(elementId, args, getLocale()));
}

export async function setTractionOverride(
  elementId: string,
  args: SetTractionOverrideArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.setTractionOverride(elementId, args, getLocale()));
}

// ── Prototype commands ────────────────────────────────────────────────────────

export async function getPrototypes(): Promise<SafeResult<PrototypeView[]>> {
  return safeCmd(() => commands.getPrototypes(getLocale()));
}

export async function createPrototype(args: PrototypeArgs): Promise<SafeResult<PrototypeView>> {
  return safeCmd(() => commands.createPrototype(args, getLocale()));
}

// ── Formation category commands ───────────────────────────────────────────────

export async function getFormationCategories(): Promise<SafeResult<FormationCategoryView[]>> {
  return safeCmd(() => commands.getFormationCategories());
}

export async function createFormationCategory(
  args: CreateFormationCategoryArgs
): Promise<SafeResult<FormationCategoryView>> {
  return safeCmd(() => commands.createFormationCategory(args));
}

export async function renameFormationCategory(
  id: string,
  args: RenameFormationCategoryArgs
): Promise<SafeResult<FormationCategoryView>> {
  return safeCmd(() => commands.renameFormationCategory(id, args));
}

export async function getMissingModels(): Promise<SafeResult<MissingModelView[]>> {
  return safeCmd(() => commands.getMissingModels(getLocale()));
}

export async function addFormationSource(
  formationId: string,
  args: SourceContent
): Promise<SafeResult<FormationSource>> {
  return safeCmd(() => commands.addFormationSource(formationId, args));
}

export async function updateFormationSource(
  id: string,
  args: SourceContent
): Promise<SafeResult<FormationSource>> {
  return safeCmd(() => commands.updateFormationSource(id, args));
}

export async function deleteFormationSource(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteFormationSource(id));
}

/** Shows the page that a source links to in the browser of the system */
export async function openFormationSource(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.openFormationSource(id));
}

export async function deleteFormationCategory(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteFormationCategory(id));
}

// ── Lookups in other features ─────────────────────────────────────────────────

export async function getRailwayCompanies(): Promise<SafeResult<RailwayCompany[]>> {
  return safeCmd(() => commands.getRailwayCompanies());
}
