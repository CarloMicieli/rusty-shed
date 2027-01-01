<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import type { LiveryView, PrototypeView, RollingStockCategory } from '#lib/bindings.ts';
  import { Button, HeaderAction, PageHeader, Skeleton } from '#lib/components/index.ts';
  import SymbolImage from '#lib/components/rolling-stock-symbol/SymbolImage.svelte';
  import FilterBar from '#lib/components/filters/FilterBar.svelte';
  import { getCategoryOptions, getSubcategoryOptions } from '#lib/utils/vehicle-options.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.ts';
  import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import LibraryTable from '#lib/features/prototypes/components/LibraryTable.svelte';
  import LiveryFormDrawer from '#lib/features/prototypes/components/LiveryFormDrawer.svelte';
  import PrototypeFormDrawer from '#lib/features/prototypes/components/PrototypeFormDrawer.svelte';
  import { filterLiveries, filterPrototypes, prototypeName } from '#lib/utils/prototypes.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { SafeResult } from '#lib/shared/domain/index.ts';
  import { CategoryFilter } from '#lib/state/category-filter.svelte.ts';
  import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
  import { toaster } from '#lib/toaster.ts';
  import { ROLLING_STOCK_CATEGORIES, rollingStockCategoryLabel } from '#lib/utils/enum-options.ts';
  import type { Sort } from '#lib/utils/sorting.ts';

  const prototypeLibrary = getPrototypeLibrary();

  type Tab = 'prototypes' | 'liveries';
  /** What is being edited; the item is null for a new one */
  type Editing =
    | { kind: 'prototypes'; item: PrototypeView | null }
    | { kind: 'liveries'; item: LiveryView | null };

  let tab = $state<Tab>('prototypes');
  let query = $state('');
  let prototypeSort = $state.raw<Sort<string> | null>(null);
  let liverySort = $state.raw<Sort<string> | null>(null);
  let editing = $state.raw<Editing | null>(null);
  let deletion = $state.raw<{
    title: string;
    name: string;
    run: () => Promise<SafeResult<null>>;
  } | null>(null);

  const categories = getCategoryOptions();
  // Some types belong to more than one category, and are offered once
  const subcategories = ROLLING_STOCK_CATEGORIES.flatMap((category) =>
    getSubcategoryOptions(category)
  ).filter(
    ({ id }, index, all) => id !== '' && all.findIndex((other) => other.id === id) === index
  );
  const all = $derived([
    ...(prototypeLibrary.prototypes ?? []),
    ...(prototypeLibrary.liveries ?? [])
  ]);

  // Kept when the tab changes, as both lists have companies
  const companyFilter = new FacetFilters<PrototypeView | LiveryView>(
    () => all,
    [
      {
        id: 'companies',
        title: m.controlpanel_section_companies,
        valueOf: (item) => item.railwayCompanyId,
        label: (id) => all.find((item) => item.railwayCompanyId === id)?.railwayCompanyName ?? id
      }
    ]
  );
  /** The prototypes that the category chips count */
  const searched = $derived(
    filterPrototypes(prototypeLibrary.prototypes ?? [], { query }).filter((item) =>
      companyFilter.matches(item)
    )
  );
  const categoryFilter = new CategoryFilter<PrototypeView, RollingStockCategory>(
    () => prototypeLibrary.prototypes ?? [],
    () => searched,
    {
      values: ROLLING_STOCK_CATEGORIES,
      valueOf: (item) => item.category,
      label: rollingStockCategoryLabel
    }
  );
  // A part of the category: only those of the selected ones are offered
  const subcategoryFilter = new FacetFilters<PrototypeView>(
    () => (prototypeLibrary.prototypes ?? []).filter((item) => categoryFilter.matches(item)),
    [
      {
        id: 'subcategories',
        title: m.controlpanel_section_subcategories,
        valueOf: (item) => item.rollingStockType ?? null,
        label: (id) => subcategories.find((option) => option.id === id)?.label ?? id,
        order: subcategories.map(({ id }) => id)
      }
    ]
  );

  const prototypes = $derived(
    searched.filter((item) => categoryFilter.matches(item) && subcategoryFilter.matches(item))
  );
  const liveries = $derived(
    filterLiveries(prototypeLibrary.liveries ?? [], { query }).filter((item) =>
      companyFilter.matches(item)
    )
  );
  const filterGroups = $derived(
    tab === 'prototypes'
      ? [...companyFilter.groups, ...subcategoryFilter.groups]
      : companyFilter.groups
  );
  const hasActiveFilters = $derived(
    query.trim() !== '' ||
      companyFilter.isActive ||
      (tab === 'prototypes' && (categoryFilter.isActive || subcategoryFilter.isActive))
  );
  /** For a new livery: the company that is looked at, unless there are more */
  const onlyCompanyId = $derived.by(() => {
    const [company, ...others] = companyFilter.groups
      .flatMap((group) => group.options)
      .filter((option) => option.selected);
    return company && others.length === 0 ? company.value : '';
  });
  const searchLabel = $derived(tab === 'prototypes' ? m.prototypes_search() : m.liveries_search());

  const tabs = [
    { value: 'prototypes', label: m.prototypes_tab_prototypes() },
    { value: 'liveries', label: m.prototypes_tab_liveries() }
  ];

  function typeLabel(prototype: PrototypeView): string | null {
    return (
      getSubcategoryOptions(prototype.category).find(
        (option) => option.id !== '' && option.id === prototype.rollingStockType
      )?.label ?? null
    );
  }

  function categoryLabel(prototype: PrototypeView): string | null {
    return categories.find((option) => option.id === prototype.category)?.label ?? null;
  }

  function clearFilters() {
    query = '';
    companyFilter.clear();
    categoryFilter.clear();
    subcategoryFilter.clear();
  }

  async function handleDelete() {
    const confirmed = deletion;
    deletion = null;
    if (!confirmed) return;
    const result = await confirmed.run();
    if (result.ok) return;
    console.error('[Prototypes] Failed to delete:', result.error);
    toaster.error({ title: m.prototypes_error_delete() });
  }

  onMount(() => {
    void prototypeLibrary.load();
  });
</script>

<svelte:head>
  <title>{m.app_prototypes()}</title>
</svelte:head>

{#snippet noResults(message: string)}
  <div
    class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
  >
    <p class="text-lg font-semibold">{message}</p>
    <Button variant="outline" onclick={clearFilters}>{m.collection_clear_filters()}</Button>
  </div>
{/snippet}

<div class="mb-10 space-y-6">
  <PageHeader
    title={m.app_prototypes()}
    subtitle={m.app_nav_group_library()}
    description={m.prototypes_subtitle()}
  >
    {#snippet actions()}
      <HeaderAction
        label={tab === 'prototypes' ? m.prototypes_add() : m.liveries_add()}
        icon={Plus}
        onclick={() => (editing = { kind: tab, item: null })}
      />
    {/snippet}
  </PageHeader>

  {#if prototypeLibrary.error}
    <div
      class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
      role="alert"
    >
      <p class="font-semibold text-destructive">{m.prototypes_error_load()}</p>
      <p class="text-sm text-muted-foreground">{prototypeLibrary.error}</p>
      <Button variant="outline" onclick={() => void prototypeLibrary.load()}>
        {m.maintenance_error_retry()}
      </Button>
    </div>
  {:else if prototypeLibrary.prototypes === null}
    <div class="space-y-3" role="status" aria-label={m.prototypes_loading()}>
      {#each { length: 6 }, i (i)}
        <Skeleton class="h-14 w-full" />
      {/each}
    </div>
  {:else}
    <Tabs bind:value={tab} class="gap-4">
      <TabsList
        aria-label={m.app_prototypes()}
        class="h-auto w-full justify-start gap-2 overflow-x-auto bg-transparent p-0.5"
      >
        {#each tabs as { value, label } (value)}
          <TabsTrigger
            {value}
            class="h-11 flex-none cursor-pointer border-border px-3 text-muted-foreground hover:text-foreground data-[state=active]:border-primary data-[state=active]:bg-primary/15 data-[state=active]:text-foreground data-[state=active]:shadow-none md:h-9"
          >
            {label}
          </TabsTrigger>
        {/each}
      </TabsList>

      <FilterBar
        bind:query
        {searchLabel}
        groups={filterGroups}
        {hasActiveFilters}
        resultCount={tab === 'prototypes' ? prototypes.length : liveries.length}
        onClear={clearFilters}
        categories={tab === 'prototypes' ? categoryFilter.group : undefined}
        countLabel={tab === 'prototypes'
          ? m.prototypes_result_count({ count: prototypes.length })
          : m.liveries_result_count({ count: liveries.length })}
      />

      <TabsContent value="prototypes">
        {#if prototypes.length === 0}
          {@render noResults(m.rolling_stock_prototype_no_results())}
        {:else}
          <LibraryTable
            items={prototypes}
            label={m.prototypes_tab_prototypes()}
            nameTitle={m.prototypes_class()}
            name={prototypeName}
            bind:sort={prototypeSort}
            columns={[
              {
                key: 'nickname',
                title: m.prototypes_nickname(),
                class: 'hidden @xl:table-cell',
                value: (item) => item.friendlyName ?? null
              },
              {
                key: 'family',
                title: m.prototypes_family(),
                class: 'hidden @2xl:table-cell',
                value: (item) => item.familyCode ?? null
              },
              {
                key: 'category',
                title: m.rolling_stock_field_category(),
                class: 'hidden @3xl:table-cell',
                value: categoryLabel
              },
              {
                key: 'type',
                title: m.rolling_stock_field_type(),
                class: 'hidden @4xl:table-cell',
                value: typeLabel
              }
            ]}
            onEdit={(item) => (editing = { kind: 'prototypes', item })}
            onDelete={(item) =>
              (deletion = {
                title: m.prototypes_delete_title(),
                name: prototypeName(item),
                run: () => prototypeLibrary.deletePrototype(item.id)
              })}
          >
            {#snippet picture(item)}
              <SymbolImage vehicle={item} class="w-20 @3xl:w-32" />
            {/snippet}
          </LibraryTable>
        {/if}
      </TabsContent>

      <TabsContent value="liveries">
        {#if liveries.length === 0}
          {@render noResults(m.liveries_no_results())}
        {:else}
          <LibraryTable
            items={liveries}
            label={m.prototypes_tab_liveries()}
            nameTitle={m.rolling_stock_field_livery()}
            name={(item) => item.name}
            bind:sort={liverySort}
            columns={[]}
            onEdit={(item) => (editing = { kind: 'liveries', item })}
            onDelete={(item) =>
              (deletion = {
                title: m.liveries_delete_title(),
                name: item.name,
                run: () => prototypeLibrary.deleteLivery(item.id)
              })}
          />
        {/if}
      </TabsContent>
    </Tabs>
  {/if}
</div>

{#if editing?.kind === 'prototypes'}
  <PrototypeFormDrawer
    prototype={editing.item}
    onSaved={() => (editing = null)}
    onClose={() => (editing = null)}
  />
{:else if editing?.kind === 'liveries'}
  <LiveryFormDrawer
    livery={editing.item}
    companyId={onlyCompanyId}
    onSaved={() => (editing = null)}
    onClose={() => (editing = null)}
  />
{/if}

{#if deletion}
  <AlertDialog.Root open onOpenChange={(open) => !open && (deletion = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{deletion.title}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.prototypes_delete_message({ name: deletion.name })}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleDelete()}>
          {m.common_delete()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
