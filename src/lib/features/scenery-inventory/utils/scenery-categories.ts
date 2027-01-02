import type {
  SceneryCategory,
  SceneryCategoryGroup,
  SceneryInventoryItemView
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { Facet } from '#lib/state/facet-filters.svelte.ts';
import type { SelectOption } from '#lib/types/select-option.ts';
import { SCENERY_CATEGORIES } from '../services/scenery-categories';

const GROUPS: Record<SceneryCategoryGroup, () => string> = {
  ROAD_VEHICLES: m.scenery_group_road_vehicles,
  BALLAST_AND_TRACKBED: m.scenery_group_ballast_and_trackbed,
  BRIDGES_AND_INFRASTRUCTURE: m.scenery_group_bridges_and_infrastructure,
  TERRAIN_AND_GROUNDWORK: m.scenery_group_terrain_and_groundwork,
  FLORA: m.scenery_group_flora,
  RAILWAY_STRUCTURES: m.scenery_group_railway_structures,
  BUILDINGS_AND_ARCHITECTURE: m.scenery_group_buildings_and_architecture,
  BUILDING_COMPONENTS: m.scenery_group_building_components,
  LEISURE_AND_ATTRACTIONS: m.scenery_group_leisure_and_attractions,
  CIVIC_AND_EMERGENCY_SERVICES: m.scenery_group_civic_and_emergency_services,
  PROPS_CARGO_AND_VIGNETTES: m.scenery_group_props_cargo_and_vignettes,
  PAINTS_AND_GLUES: m.scenery_group_paints_and_glues
};

const CATEGORIES: Record<SceneryCategory, () => string> = {
  CARS: m.scenery_category_cars,
  TRUCKS: m.scenery_category_trucks,
  BUSES: m.scenery_category_buses,
  BALLAST: m.scenery_category_ballast,
  BRIDGES_AND_ACCESSORIES: m.scenery_category_bridges_and_accessories,
  WALLS: m.scenery_category_walls,
  WALLS_AND_FENCES: m.scenery_category_walls_and_fences,
  FINISHED_TERRAIN: m.scenery_category_finished_terrain,
  STREETS_AND_PLACES: m.scenery_category_streets_and_places,
  PLANTS: m.scenery_category_plants,
  TREES: m.scenery_category_trees,
  RAILWAY_BUILDINGS: m.scenery_category_railway_buildings,
  STATIONS: m.scenery_category_stations,
  CASTLE: m.scenery_category_castle,
  FARM: m.scenery_category_farm,
  HOUSES: m.scenery_category_houses,
  TRADE_AND_INDUSTRY: m.scenery_category_trade_and_industry,
  DOORS: m.scenery_category_doors,
  ROOFS: m.scenery_category_roofs,
  CAMPING: m.scenery_category_camping,
  FUNFAIR_AND_ZOO: m.scenery_category_funfair_and_zoo,
  FIRE_BRIGADE: m.scenery_category_fire_brigade,
  POLICE_ACCESSORIES: m.scenery_category_police_accessories,
  DECORATION: m.scenery_category_decoration,
  DECORATION_SCENES: m.scenery_category_decoration_scenes,
  GOODS: m.scenery_category_goods,
  PAINTS: m.scenery_category_paints,
  GLUES: m.scenery_category_glues
};

/** The option of the filter for the products without a category */
const NONE = 'NONE';

export function sceneryCategoryLabel(category: SceneryCategory): string {
  return CATEGORIES[category]();
}

export function sceneryGroupLabel(group: SceneryCategoryGroup): string {
  return GROUPS[group]();
}

/** Sorts by label, in the language of the app rather than that of the system */
function byLabel<T>(values: readonly T[], label: (value: T) => string): T[] {
  const { compare } = new Intl.Collator(getLocale(), { sensitivity: 'base' });
  return values.toSorted((a, b) => compare(label(a), label(b)));
}

/** The groups in alphabetical order */
export function sceneryGroups(): SceneryCategoryGroup[] {
  return byLabel(
    SCENERY_CATEGORIES.map(({ group }) => group),
    sceneryGroupLabel
  );
}

/** The categories in alphabetical order, whatever their group */
function sceneryCategories(): SceneryCategory[] {
  return byLabel(
    SCENERY_CATEGORIES.flatMap(({ categories }) => [...categories]),
    sceneryCategoryLabel
  );
}

/** Every category, under its group */
export function sceneryCategoryOptions(): SelectOption[] {
  const categories = sceneryCategories();
  return sceneryGroups().flatMap((group) =>
    categories
      .filter((category) => groupOf(category) === group)
      .map((value) => ({
        value,
        label: sceneryCategoryLabel(value),
        group: sceneryGroupLabel(group)
      }))
  );
}

function groupOf(category: SceneryCategory): SceneryCategoryGroup | null {
  const found = SCENERY_CATEGORIES.find(({ categories }) =>
    (categories as readonly SceneryCategory[]).includes(category)
  );
  return found?.group ?? null;
}

export interface SceneryGroup {
  /** Null for the products without a category */
  id: SceneryCategoryGroup | null;
  label: string;
  items: SceneryInventoryItemView[];
}

/** Splits the products by group, in alphabetical order and without empty groups */
export function groupSceneryItems(items: SceneryInventoryItemView[]): SceneryGroup[] {
  const idOf = ({ product }: SceneryInventoryItemView) =>
    product.category ? groupOf(product.category) : null;
  return [...sceneryGroups(), null]
    .map((id) => ({
      id,
      label: id ? sceneryGroupLabel(id) : m.scenery_category_none(),
      items: items.filter((item) => idOf(item) === id)
    }))
    .filter((group) => group.items.length > 0);
}

/** What the scenery can be filtered by, next to the text */
export const SCENERY_FACETS: readonly Facet<SceneryInventoryItemView>[] = [
  {
    id: 'group',
    title: m.scenery_category_group,
    valueOf: ({ product }) => (product.category ? groupOf(product.category) : null),
    label: (value) => sceneryGroupLabel(value as SceneryCategoryGroup),
    order: sceneryGroups
  },
  {
    id: 'category',
    title: m.scenery_category,
    valueOf: ({ product }) => product.category ?? NONE,
    label: (value) =>
      value === NONE ? m.scenery_category_none() : sceneryCategoryLabel(value as SceneryCategory),
    order: () => [...sceneryCategories(), NONE]
  }
];
