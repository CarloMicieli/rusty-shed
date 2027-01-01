<script lang="ts">
  import { Checkbox } from '#lib/components/index.ts';
  import FilterBar from '#lib/components/filters/FilterBar.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { getPublicationsContext } from '../PublicationsState.svelte';

  const publications = getPublicationsContext();
</script>

<div class="space-y-3">
  <FilterBar
    bind:query={publications.query}
    searchLabel={m.publications_search()}
    groups={publications.filters.groups}
    hasActiveFilters={publications.hasActiveFilters}
    resultCount={publications.visible.length}
    onClear={() => publications.clearFilters()}
  />
  {#if publications.series.length > 0}
    <label class="flex min-h-11 w-fit cursor-pointer items-center gap-2 text-sm md:min-h-9">
      <Checkbox bind:checked={publications.bySeries} />
      {m.publications_group_by_series()}
    </label>
  {/if}
</div>
