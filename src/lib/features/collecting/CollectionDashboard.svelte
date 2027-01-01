<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import X from '@lucide/svelte/icons/x';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import Rows3 from '@lucide/svelte/icons/rows-3';
  import * as m from '#lib/paraglide/messages.js';
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { goto } from '$app/navigation';
  import { getCollectionContext, availableScales } from './CollectionState.svelte';
  import type { StatusFilter } from './CollectionState.svelte';
  import { Button } from '#lib/components/index.ts';
  import HeaderAction from '#lib/components/HeaderAction.svelte';
  import PageHeader from '#lib/components/PageHeader.svelte';

  const collectionService = getCollectionContext();

  import type { CollectionItemView } from '#lib/bindings.ts';

  import { RailwayModelPreviewCard } from '#lib/features/catalog/index.ts';
  import VirtualGrid from '#lib/components/VirtualGrid.svelte';
  import { collectionItemToCardData } from './utils/cardDataMapper';
  import { showDeleteResult } from './utils/delete-message';
  import FilterBar from '#lib/components/filters/FilterBar.svelte';
  import { buildFilterGroups } from './utils/filter-groups';
  import CollectionSortMenu from './components/CollectionSortMenu.svelte';
  import CollectionTableView from './components/CollectionTableView.svelte';
  import AddCollectionItemDrawer from './components/AddCollectionItemDrawer.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';

  // Matches the breakpoint where the navigation sidebar appears
  const isWide = new MediaQuery('min-width: 1024px');

  function useCollectionUI() {
    let showDrawer = $state(false);
    // Until the user picks one: table where there is room for its columns
    let chosenView = $state<'grid' | 'table' | null>(null);
    const viewMode = $derived(chosenView ?? (isWide.current ? 'table' : 'grid'));
    let editing = $state<CollectionItemView | null>(null);

    const startCreate = () => {
      editing = null;
      showDrawer = true;
    };

    const edit = (item: CollectionItemView) => {
      editing = item;
      showDrawer = true;
    };

    const closeDrawer = () => {
      showDrawer = false;
      editing = null;
    };

    const setViewMode = (mode: 'grid' | 'table') => {
      chosenView = mode;
    };

    return {
      get showDrawer() {
        return showDrawer;
      },
      set showDrawer(value: boolean) {
        showDrawer = value;
      },
      get viewMode() {
        return viewMode;
      },
      get editing() {
        return editing;
      },
      startCreate,
      edit,
      closeDrawer,
      setViewMode
    };
  }

  const ui = useCollectionUI();

  async function deleteItem(id: string) {
    showDeleteResult(await collectionService.deleteItem(id));
  }

  const visibleItems = $derived(collectionService.visibleItems);
  const filteredItems = $derived(collectionService.filteredItems);
  const filters = $derived(collectionService.filters);
  const isLoading = $derived(collectionService.isLoading);
  const isCollectionEmpty = $derived(visibleItems.length === 0);

  // Control Panel derived values — dynamic options from live collection
  const availableScaleOptions = $derived.by(() => {
    const ids = collectionService.availableScaleIds;
    return availableScales.filter((s) => ids.includes(s.id) || filters.scales.has(s.id));
  });
  const availableCompanies = $derived(collectionService.availableCompanies);
  const availableCategories = $derived(collectionService.availableCategories);
  const availableEpochs = $derived(collectionService.availableEpochs);
  const hasActiveFilters = $derived(collectionService.hasActiveFilters);

  onMount(() => {
    void collectionService.fetchCollection();
  });

  function handleToggleScale(scale: string) {
    collectionService.toggleScale(scale);
  }

  function handleToggleCompany(company: string) {
    collectionService.toggleCompany(company);
  }

  function handleToggleCategory(category: string) {
    collectionService.toggleCategory(category);
  }

  function handleToggleEpoch(epoch: string) {
    collectionService.toggleEpoch(epoch);
  }

  function handleToggleStatus(status: StatusFilter) {
    collectionService.toggleStatus(status);
  }

  function handleClear() {
    collectionService.clearFilters();
  }

  function openItem(item: CollectionItemView) {
    goto(`/collection/${item.id.split(':').pop()}`);
  }

  const filterGroups = $derived(
    buildFilterGroups({
      filters,
      availableScales: availableScaleOptions,
      availableCompanies,
      availableCategories,
      availableEpochs,
      statusCounts: collectionService.statusCounts,
      categoryCounts: collectionService.categoryCounts,
      onToggleScale: handleToggleScale,
      onToggleCompany: handleToggleCompany,
      onToggleCategory: handleToggleCategory,
      onToggleEpoch: handleToggleEpoch,
      onToggleStatus: handleToggleStatus
    })
  );
  const filterMenus = $derived(filterGroups.filter((group) => group.id !== 'categories'));
  const categories = $derived(filterGroups.find((group) => group.id === 'categories'));
</script>

{#snippet LoadingSkeleton()}
  <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
    {#each Array.from({ length: 6 }, (_, i) => i) as i (i)}
      <div
        class="h-56 animate-pulse rounded-xl bg-muted"
        aria-label={m.collection_loading_card()}
      ></div>
    {/each}
  </div>
{/snippet}

{#snippet CollectionEmptyState()}
  <EmptyState
    icon={TrainFront}
    title={m.collection_add_first()}
    description={m.collection_empty_caption()}
    ctaLabel={m.collection_add_item()}
    onCta={ui.startCreate}
  />
{/snippet}

{#snippet NoResults()}
  <div
    class="flex flex-col items-center justify-center space-y-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
  >
    <X class="text-muted-foreground" size={28} />
    <h3 class="text-lg font-semibold">{m.collection_no_results()}</h3>
    <Button variant="outline" onclick={handleClear}>
      {m.collection_clear_filters()}
    </Button>
  </div>
{/snippet}

<svelte:head>
  <title>{m.collection_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <!-- Page Header -->
  <div class="-mx-8 -mt-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
    <PageHeader
      title={m.collection_title()}
      subtitle={m.collection_subtitle()}
      description={m.collection_description()}
    >
      {#snippet actions()}
        {#if !isCollectionEmpty}
          <HeaderAction
            label={m.collection_add_model()}
            icon={TrainFront}
            compactIcon={Plus}
            size="sm"
            class="lg:shadow-lg lg:shadow-amber-500/10"
            onclick={ui.startCreate}
          />
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 lg:pt-6">
    {#if !isCollectionEmpty}
      <FilterBar
        bind:query={() => filters.query, collectionService.setQuery}
        searchLabel={m.collection_search_placeholder()}
        groups={filterMenus}
        {hasActiveFilters}
        activeCount={collectionService.activeFilterCount}
        resultCount={filteredItems.length}
        onClear={handleClear}
        {categories}
        countLabel={m.collection_result_count({ count: filteredItems.length })}
      >
        {#snippet controls()}
          <CollectionSortMenu
            sort={collectionService.sort}
            onSort={collectionService.sortBy}
            onReverse={collectionService.reverseSort}
          />
          <div class="flex gap-1 rounded-lg border border-border p-0.5">
            {@render ViewButton('grid', m.view_grid(), LayoutGrid)}
            {@render ViewButton('table', m.view_table(), Rows3)}
          </div>
        {/snippet}
      </FilterBar>
    {/if}

    {#if isLoading && visibleItems.length === 0}
      {@render LoadingSkeleton()}
    {:else if visibleItems.length === 0}
      {@render CollectionEmptyState()}
    {:else if filteredItems.length === 0}
      {@render NoResults()}
    {:else if ui.viewMode === 'grid'}
      <!--
        VirtualGrid renders only the rows currently visible in the scroll
        viewport. itemHeight is an estimate of the card's rendered height;
        overscan keeps a few extra rows mounted to prevent blank flashes.
      -->
      <VirtualGrid items={filteredItems} itemHeight={340} itemMinWidth={240} gap={16} overscan={3}>
        {#snippet children(item, _idx)}
          <div
            role="button"
            tabindex={0}
            class="cursor-pointer"
            onclick={() => openItem(item)}
            onkeydown={(e) => {
              // The buttons inside the card handle their own keys
              if (e.target !== e.currentTarget) return;
              if (e.key === 'Enter' || e.key === ' ') {
                e.preventDefault();
                openItem(item);
              }
            }}
          >
            <RailwayModelPreviewCard
              model={collectionItemToCardData(item)}
              vehicleIds={item.rollingStocks.map(({ id }) => id)}
              onDelete={item.removedDate == null ? () => void deleteItem(item.id) : undefined}
            />
          </div>
        {/snippet}
      </VirtualGrid>
    {:else}
      <CollectionTableView
        items={filteredItems}
        sort={collectionService.sort}
        onSort={collectionService.toggleSort}
      />
    {/if}
  </div>
</div>

<AddCollectionItemDrawer open={ui.showDrawer} onClose={ui.closeDrawer} onSuccess={ui.closeDrawer} />

{#snippet ViewButton(mode: 'grid' | 'table', label: string, Icon: typeof LayoutGrid)}
  <button
    type="button"
    class={[
      'flex size-10 cursor-pointer items-center justify-center rounded transition-colors md:size-8',
      ui.viewMode === mode
        ? 'bg-muted text-foreground'
        : 'text-muted-foreground hover:text-foreground'
    ]}
    onclick={() => ui.setViewMode(mode)}
    title={label}
    aria-label={label}
    aria-pressed={ui.viewMode === mode}
  >
    <Icon size={16} />
  </button>
{/snippet}
