/**
 * Pure traction evaluation functions.
 *
 * These mirror the Rust domain logic so the UI can compute traction state
 * without waiting for a round-trip to the backend.
 */

import type { FormationElementView } from '#lib/bindings.ts';

/**
 * Returns `true` if this element counts as an effective traction source.
 *
 * Logic mirrors `FormationElementView.is_traction_slot` from the backend:
 * - prototype must be motorized (`isMotorized = true`)
 * - `traction_override !== -1` (not force-excluded)
 * - If `defaultIsDummy`, it only counts when `traction_override === 1`
 * - A non-motorized unit with `traction_override === 1` counts as traction
 */
export function isTractionSlot(element: FormationElementView): boolean {
  const { prototype, traction_override } = element;

  // Force-include: any unit with override = 1 counts as traction
  if (traction_override === 1) return true;

  // Force-exclude
  if (traction_override === -1) return false;

  // Default: motorized AND not a dummy
  return prototype.isMotorized && !prototype.defaultIsDummy;
}

/**
 * Returns `true` if the formation has at least one effective traction slot.
 */
export function hasTraction(elements: FormationElementView[]): boolean {
  return elements.some(isTractionSlot);
}

/**
 * The override that makes the vehicle pull the train, or stop doing so. Without
 * one when that is what its prototype does anyway.
 */
export function toggledTractionOverride(element: FormationElementView): number {
  const wanted = !isTractionSlot(element);
  const byDefault = element.prototype.isMotorized && !element.prototype.defaultIsDummy;
  if (wanted === byDefault) return 0;
  return wanted ? 1 : -1;
}
