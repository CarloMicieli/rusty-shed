<script lang="ts">
  import Eraser from '@lucide/svelte/icons/eraser';
  import Plus from '@lucide/svelte/icons/plus';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import X from '@lucide/svelte/icons/x';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import Rows3 from '@lucide/svelte/icons/rows-3';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { goto } from '$app/navigation';
  import { getCollectionContext, availableScales } from './CollectionState.svelte';
  import type { StatusFilter } from './CollectionState.svelte';
  import { Button, Badge, Input } from '#lib/components/index.ts';
  import HeaderAction from '#lib/components/HeaderAction.svelte';
  import PageHeader from '#lib/components/PageHeader.svelte';

  const collectionService = getCollectionContext();

  import type { Category, CollectionItemView } from '#lib/bindings.ts';
  import { categoryLabel } from '#lib/utils/enum-options.ts';

  import { RailwayModelPreviewCard } from '#lib/features/catalog/index.ts';
  import VirtualGrid from '#lib/components/VirtualGrid.svelte';
  import { collectionItemToCardData } from './utils/cardDataMapper';
  import { showDeleteResult } from './utils/delete-message';
  import FilterSheet from './components/FilterSheet.svelte';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import FilterMenu from './components/FilterMenu.svelte';
  import CollectionItemPanel from './components/CollectionItemPanel.svelte';
  import {
    buildFilterGroups,
    statusFilterLabel,
    type FilterGroupsProps
  } from './utils/filter-groups';
  import CollectionTableView from './components/CollectionTableView.svelte';
  import AddCollectionItemDrawer from './components/AddCollectionItemDrawer.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';

  const drawers = getGlobalDrawers();

  // Matches the breakpoint where the navigation sidebar appears
  const isWide = new MediaQuery('min-width: 1024px');

  function useCollectionUI() {
    let showDrawer = $state(false);
    let showFilterSheet = $state(false);
    // Until the user picks one: table where there is room for the details panel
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
      get showFilterSheet() {
        return showFilterSheet;
      },
      set showFilterSheet(value: boolean) {
        showFilterSheet = value;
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
    return availableScales.filter((s) => ids.includes(s.id));
  });
  const availableCompanies = $derived(collectionService.availableCompanies);
  const availableCategories = $derived(collectionService.availableCategories);
  const availableEpochs = $derived(collectionService.availableEpochs);
  const hasActiveFilters = $derived(collectionService.hasActiveFilters);
  const activeFilterCount = $derived(collectionService.activeFilterCount);

  onMount(() => {
    void collectionService.fetchCollection();
  });

  function handleSearch(query: string) {
    collectionService.setQuery(query);
  }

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

  const filterProps = $derived<FilterGroupsProps>({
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
  });
  const filterGroups = $derived(buildFilterGroups(filterProps));
  const filterMenus = $derived(filterGroups.filter((group) => group.id !== 'categories'));
  const categoryOptions = $derived(
    filterGroups.find((group) => group.id === 'categories')?.options ?? []
  );

  const activeFilters = $derived([
    ...[...filters.statuses].map((status) => ({
      key: `status-${status}`,
      label: statusFilterLabel(status),
      remove: () => collectionService.toggleStatus(status)
    })),
    ...[...filters.scales].map((scale) => ({
      key: `scale-${scale}`,
      label: availableScales.find((s) => s.id === scale)?.display ?? scale,
      remove: () => collectionService.toggleScale(scale)
    })),
    ...[...filters.epochs].map((epoch) => ({
      key: `epoch-${epoch}`,
      label: `${m.depot_era()} ${epoch}`,
      remove: () => collectionService.toggleEpoch(epoch)
    })),
    ...[...filters.categories].map((category) => ({
      key: `category-${category}`,
      label: categoryLabel(category as Category),
      remove: () => collectionService.toggleCategory(category)
    })),
    ...[...filters.companies].map((company) => ({
      key: `company-${company}`,
      label: company,
      remove: () => collectionService.toggleCompany(company)
    })),
    ...[...filters.tags].map((tag) => ({
      key: `tag-${tag}`,
      label: tag,
      remove: () => collectionService.toggleTag(tag)
    }))
  ]);

  let selectedId = $state<string | null>(null);
  const showPanel = $derived(isWide.current && ui.viewMode === 'table');
  // Falls back to the first result when the selected model is filtered out
  const selectedItem = $derived(
    filteredItems.find((item) => item.id === selectedId) ?? filteredItems[0] ?? null
  );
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
      <div class="flex flex-wrap gap-2">
        <Input
          type="search"
          class="h-11 min-w-0 flex-1 md:h-9 md:min-w-56"
          aria-label={m.collection_search_placeholder()}
          placeholder={m.collection_search_placeholder()}
          value={filters.query}
          oninput={(e) => handleSearch(e.currentTarget.value)}
        />
        <!-- Mobile: every filter lives in a bottom sheet -->
        <Button
          variant="outline"
          class="h-11 md:hidden"
          aria-haspopup="dialog"
          aria-expanded={ui.showFilterSheet}
          aria-label={activeFilterCount > 0
            ? m.collection_filters_active_aria({ count: activeFilterCount })
            : undefined}
          onclick={() => (ui.showFilterSheet = true)}
        >
          <SlidersHorizontal size={18} />
          {m.collection_filters_title()}
          {#if activeFilterCount > 0}
            <Badge variant="default">{activeFilterCount}</Badge>
          {/if}
        </Button>
        <div class="hidden flex-wrap gap-2 md:flex">
          {#each filterMenus as group (group.id)}
            <FilterMenu {group} />
          {/each}
          {#if hasActiveFilters}
            <Button variant="ghost" onclick={handleClear}>
              <Eraser aria-hidden="true" />
              {m.controlpanel_clear_all()}
            </Button>
          {/if}
        </div>
      </div>

      <div class="flex items-center gap-4">
        <div
          role="group"
          aria-label={m.controlpanel_section_categories()}
          class="hidden flex-wrap gap-2 md:flex"
        >
          {#each categoryOptions as option (option.value)}
            <FilterChip {option} />
          {/each}
        </div>
        <p class="text-sm whitespace-nowrap text-muted-foreground md:ml-auto" aria-live="polite">
          {m.collection_result_count({ count: filteredItems.length })}
        </p>
        <div class="ml-auto flex gap-1 rounded-lg border border-border p-0.5 md:ml-0">
          {@render ViewButton('grid', m.view_grid(), LayoutGrid)}
          {@render ViewButton('table', m.view_table(), Rows3)}
        </div>
      </div>

      {#if activeFilters.length > 0}
        <div class="flex flex-wrap gap-2">
          {#each activeFilters as filter (filter.key)}
            <Badge variant="default" class="gap-1.5 pr-1 pl-2.5 text-xs">
              {filter.label}
              <button
                type="button"
                onclick={filter.remove}
                class="cursor-pointer rounded-sm p-0.5 transition-colors hover:bg-background/20"
                aria-label={m.collection_remove_filter({ filter: filter.label })}
              >
                <X size={14} />
              </button>
            </Badge>
          {/each}
        </div>
      {/if}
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
    {:else if showPanel}
      <div class="flex items-start gap-6">
        <div class="min-w-0 flex-1">
          <CollectionTableView
            items={filteredItems}
            selectedId={selectedItem?.id ?? null}
            onRowClick={(item) => (selectedId = item.id)}
            onRowOpen={openItem}
          />
        </div>
        {#if selectedItem}
          <div class="sticky top-0 w-72 shrink-0 xl:w-80">
            <CollectionItemPanel
              item={selectedItem}
              onOpen={openItem}
              onLogMaintenance={drawers.logMaintenance}
              onDelete={({ id }) => void deleteItem(id)}
            />
          </div>
        {/if}
      </div>
    {:else}
      <CollectionTableView items={filteredItems} onRowClick={openItem} />
    {/if}
  </div>
</div>

<FilterSheet
  bind:open={ui.showFilterSheet}
  {...filterProps}
  {hasActiveFilters}
  resultCount={filteredItems.length}
  onClear={handleClear}
/>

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
