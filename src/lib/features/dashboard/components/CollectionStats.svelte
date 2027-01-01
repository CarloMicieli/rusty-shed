<script lang="ts">
  import type { OtherItemCounts } from '#lib/bindings.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { collectionStats } from '../utils/collection-stats';
  import StatTile from './StatTile.svelte';

  interface Props {
    /** The models on the shelf, or null while the collection is loading */
    models: number | null;
    /** What there is besides models, or null until it is loaded */
    others: OtherItemCounts | null;
  }

  const { models, others }: Props = $props();

  const stats = $derived(collectionStats(models, others));
</script>

<dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
  {#each stats as { id, label, count, note, href, icon, color } (id)}
    <StatTile
      {label}
      value={count === null ? '—' : regionalManager.formatNumber(count)}
      {note}
      {href}
      {icon}
      iconClass={color}
      isEmpty={!count}
    />
  {/each}
</dl>
