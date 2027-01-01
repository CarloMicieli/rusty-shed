import type { Scale } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import type { Facet } from '#lib/state/facet-filters.svelte.ts';
import { SCALE_DISPLAY_MAP } from '#lib/utils/enum-options.ts';

/** What the lists of vehicles are filtered by */
export interface FilterableVehicle {
  /** The class of the real vehicle, such as "E.444" */
  prototype: string | null;
  scale: Scale | null;
  company: string | null;
  epoch: string | null;
}

export const VEHICLE_FACETS: readonly Facet<FilterableVehicle>[] = [
  {
    id: 'prototypes',
    title: m.prototypes_tab_prototypes,
    valueOf: (vehicle) => vehicle.prototype
  },
  {
    id: 'scales',
    title: m.controlpanel_section_scales,
    valueOf: (vehicle) => vehicle.scale,
    label: (scale) => SCALE_DISPLAY_MAP[scale as Scale]
  },
  {
    id: 'companies',
    title: m.controlpanel_section_companies,
    valueOf: (vehicle) => vehicle.company
  },
  {
    id: 'epochs',
    title: m.controlpanel_section_epochs,
    valueOf: (vehicle) => vehicle.epoch,
    chip: (epoch) => `${m.depot_era()} ${epoch}`
  }
];
