import type { Component } from 'svelte';
import { resolve } from '$app/paths';
import LibraryBig from '@lucide/svelte/icons/library-big';
import TrainFront from '@lucide/svelte/icons/train-front';
import TrainTrack from '@lucide/svelte/icons/train-track';
import Trees from '@lucide/svelte/icons/trees';
import type { OtherItemCounts } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export interface CollectionStat {
  id: 'models' | 'publications' | 'track' | 'scenery';
  label: string;
  /** Null until it is known */
  count: number | null;
  note?: string;
  /** The page with the items */
  href: string;
  icon: Component;
  /** The colors of the icon: those of the category in the spending charts */
  color: string;
}

/**
 * The tiles of the home page, always all of them: an empty category counts 0.
 *
 * @param models the models on the shelf, or null while the collection is loading
 * @param others what there is besides models, or null until it is loaded
 */
export function collectionStats(
  models: number | null,
  others: OtherItemCounts | null
): CollectionStat[] {
  return [
    {
      id: 'models',
      label: m.home_models(),
      count: models,
      note: m.home_stats_in_collection(),
      href: resolve('collection'),
      icon: TrainFront,
      color: 'bg-chart-1/15 text-chart-1'
    },
    {
      id: 'publications',
      label: m.app_publications(),
      count: others?.ownedPublications ?? null,
      note: others ? m.home_stats_wanted({ count: others.wantedPublications }) : undefined,
      href: resolve('publications'),
      icon: LibraryBig,
      color: 'bg-chart-5/15 text-chart-5'
    },
    {
      id: 'track',
      label: m.home_stats_track(),
      count: others?.trackPieces ?? null,
      note: m.home_stats_pieces_in_stock(),
      href: resolve('accessories/tracks'),
      icon: TrainTrack,
      color: 'bg-chart-2/15 text-chart-2'
    },
    {
      id: 'scenery',
      label: m.home_stats_scenery_kits(),
      count: others?.sceneryKits ?? null,
      note: m.home_stats_in_stock(),
      href: resolve('accessories/scenery'),
      icon: Trees,
      color: 'bg-chart-2/15 text-chart-2'
    }
  ];
}
