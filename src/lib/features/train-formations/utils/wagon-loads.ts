import type { ContainerSize, FormationElementView, WagonLoad } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

const FEET: Record<ContainerSize, number> = { FEET20: 20, FEET30: 30, FEET40: 40, FEET45: 45 };

export const CONTAINER_SIZES = Object.keys(FEET) as ContainerSize[];

export function sizeLabel(size: ContainerSize): string {
  return m.formations_load_feet({ feet: FEET[size] });
}

/** "2 × 20 feet · Hapag-Lloyd" */
export function loadLabel({ size, livery, quantity }: WagonLoad): string {
  return [`${quantity} × ${sizeLabel(size)}`, livery].filter(Boolean).join(' · ');
}

/** Only a wagon carries containers */
export function canHaveLoads({ prototype }: Pick<FormationElementView, 'prototype'>): boolean {
  return prototype.category === 'FREIGHT_CAR';
}
