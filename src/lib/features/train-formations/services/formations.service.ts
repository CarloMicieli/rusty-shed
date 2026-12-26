/**
 * Formations service — typed wrappers around the tauri-specta bindings.
 *
 * Uses a `safeCmd` helper to convert tauri-specta command responses
 * to the application `SafeResult<T>` (`{ ok: true, data } | { ok: false, error }`).
 */

import { commands } from '#lib/bindings.ts';
import type {
  RailwayCompany,
  TrainFormationSummary,
  TrainFormationDetail,
  TrainFormationView,
  FormationElementView,
  PrototypeView,
  FormationCategoryView,
  CreateTrainFormationArgs,
  UpdateTrainFormationArgs,
  AddFormationElementArgs,
  ReorderFormationElementsArgs,
  AssignRollingStockToElementArgs,
  SetTractionOverrideArgs,
  PrototypeArgs,
  CreateFormationCategoryArgs
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import { normalizeError, type SafeResult } from '#lib/services/index.ts';

async function safeCmd<T>(fn: () => Promise<T>): Promise<SafeResult<T>> {
  try {
    return { ok: true, data: await fn() };
  } catch (error) {
    return { ok: false, error: normalizeError(error) };
  }
}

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

export async function deleteTrainFormation(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteTrainFormation(id));
}

// ── Formation element commands ────────────────────────────────────────────────

export async function addFormationElement(
  formationId: string,
  args: AddFormationElementArgs
): Promise<SafeResult<FormationElementView>> {
  return safeCmd(() => commands.addFormationElement(formationId, args, getLocale()));
}

export async function removeFormationElement(elementId: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.removeFormationElement(elementId));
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

// ── Lookups in other features ─────────────────────────────────────────────────

export async function getRailwayCompanies(): Promise<SafeResult<RailwayCompany[]>> {
  return safeCmd(() => commands.getRailwayCompanies());
}
