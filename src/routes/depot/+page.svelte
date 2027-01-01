<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import * as m from '#lib/paraglide/messages.js';
  import { Button, PageHeader, Skeleton } from '#lib/components/index.ts';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import { AddCollectionItemDrawer, getCollectionContext } from '#lib/features/collecting/index.ts';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import FilterBar from '#lib/components/filters/FilterBar.svelte';
  import { getDepotContext } from '#lib/features/depot/DepotState.svelte.ts';
  import DepotTable from '#lib/features/depot/components/DepotTable.svelte';
  import { groupTitle } from '#lib/features/depot/utils/group-title.ts';
  import { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';
  import { isOwnedItem } from '#lib/utils/collection-item.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';

  const depot = getDepotContext();
  const collectionState = getCollectionContext();
  const drawers = getGlobalDrawers();
  const formationUsage = new FormationUsageState();

  let showDrawer = $state(false);

  /** Models without vehicles leave the depot empty too */
  const ownsModels = $derived(collectionState.items.some(isOwnedItem));

  onMount(() => {
    void depot.load();
    void collectionState.fetchCollection();
    void formationUsage.load();
    return drawers.onSaved('purchase', () => void depot.load());
  });
</script>

<svelte:head>
  <title>{m.depot_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m.depot_title()}
      subtitle={m.app_nav_group_workshop()}
      description={m.depot_subtitle()}
    />
  </div>

  <div class="space-y-4 lg:pt-6">
    {#if depot.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.depot_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(depot.error)}</p>
        <Button variant="outline" disabled={depot.isLoading} onclick={() => void depot.load()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if !depot.hasLoaded}
      <div class="space-y-3" role="status" aria-label={m.depot_loading()}>
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if depot.isEmpty && ownsModels}
      <EmptyState
        icon={TrainFront}
        title={m.depot_empty_no_vehicles_title()}
        description={m.depot_empty_no_vehicles_caption()}
        ctaLabel={m.maintenance_create_card_open_collection()}
        onCta={() => void goto(resolve('/collection'))}
      />
    {:else if depot.isEmpty}
      <EmptyState
        icon={TrainFront}
        title={m.depot_empty_title()}
        description={m.depot_empty_caption()}
        ctaLabel={m.collection_add_item()}
        onCta={() => (showDrawer = true)}
      />
    {:else}
      <FilterBar
        bind:query={depot.query}
        searchLabel={m.depot_search_placeholder()}
        groups={depot.filters.groups}
        hasActiveFilters={depot.hasActiveFilters}
        resultCount={depot.resultCount}
        onClear={() => depot.clearFilters()}
      />

      <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div
          role="group"
          aria-label={m.controlpanel_section_categories()}
          class="flex flex-wrap gap-2"
        >
          {#each depot.groupOptions as option (option.id)}
            <FilterChip
              option={{
                label: groupTitle(option.id),
                count: option.count,
                selected: option.selected,
                onSelect: () => depot.toggleGroup(option.id)
              }}
            />
          {/each}
        </div>
        <p class="text-sm whitespace-nowrap text-muted-foreground md:ml-auto" aria-live="polite">
          {m.depot_result_count({ count: depot.resultCount })}
        </p>
      </div>

      {#if formationUsage.error}
        <p class="text-sm text-muted-foreground">{m.formations_usage_error()}</p>
      {/if}

      {#if depot.resultCount > 0}
        <DepotTable
          groups={depot.groups}
          sort={depot.sort}
          onSort={(key) => depot.toggleSort(key)}
          formationsOf={(vehicleId) => formationUsage.formationsOf(vehicleId)}
        />
      {:else}
        <div
          class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
        >
          <p class="text-lg font-semibold">{m.depot_no_results()}</p>
          <Button variant="outline" onclick={() => depot.clearFilters()}>
            {m.collection_clear_filters()}
          </Button>
        </div>
      {/if}
    {/if}
  </div>
</div>

<AddCollectionItemDrawer
  open={showDrawer}
  onClose={() => (showDrawer = false)}
  onSuccess={() => {
    showDrawer = false;
    void depot.load();
  }}
/>
