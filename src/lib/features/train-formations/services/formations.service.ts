/**
 * Formations service — typed wrappers around the tauri-specta bindings.
 *
 * Uses a `safeCmd` helper to convert tauri-specta command responses
 * to the application `SafeResult<T>` (`{ ok: true, data } | { ok: false, error }`).
 */

import { commands } from '$lib/bindings';
import type {
  CommandError,
  DepotView,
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
} from '$lib/bindings';
import { getLocale } from '$lib/paraglide/runtime.js';
import type { NormalizedError, SafeResult } from '$lib/services';

function fromCommandError(err: CommandError): NormalizedError {
  if ('DatabaseError' in err && err.DatabaseError)
    return { kind: 'database', message: err.DatabaseError.message };
  if ('NotFound' in err && err.NotFound)
    return { kind: 'not_found', message: err.NotFound.message };
  if ('ValidationError' in err) return { kind: 'validation', message: 'Validation failed' };
  if ('PermissionDenied' in err && err.PermissionDenied)
    return { kind: 'permission_denied', message: err.PermissionDenied.message };
  if ('Conflict' in err && err.Conflict) return { kind: 'unknown', message: err.Conflict.message };
  if ('BusinessRule' in err && err.BusinessRule)
    return { kind: 'unknown', message: err.BusinessRule.message };
  if ('Unknown' in err && err.Unknown)
    return { kind: 'unknown', message: err.Unknown.message ?? 'Unknown error' };
  return { kind: 'unknown', message: 'Unknown error' };
}

async function safeCmd<T>(fn: () => Promise<T>): Promise<SafeResult<T>> {
  try {
    const result = await fn();
    return { ok: true, data: result };
  } catch (e) {
    if (e !== null && typeof e === 'object') {
      return { ok: false, error: fromCommandError(e as CommandError) };
    }
    return {
      ok: false,
      error: { kind: 'unknown', message: e instanceof Error ? e.message : String(e) }
    };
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

/** Every vehicle the user has at home, which are the ones that can be assigned */
export async function getOwnedVehicles(): Promise<SafeResult<DepotView>> {
  return safeCmd(() => commands.getDepot(getLocale()));
}

export async function getRailwayCompanies(): Promise<SafeResult<RailwayCompany[]>> {
  return safeCmd(() => commands.getRailwayCompanies());
}
