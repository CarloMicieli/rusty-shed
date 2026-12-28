<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import type { LiveryView, PrototypeView, RollingStockCategory } from '#lib/bindings.ts';
  import { Button, Input, PageHeader, Skeleton } from '#lib/components/index.ts';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import { getCategoryOptions, getSubcategoryOptions } from '#lib/utils/vehicle-options.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.ts';
  import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import LibraryTable from '#lib/features/prototypes/components/LibraryTable.svelte';
  import LiveryFormDrawer from '#lib/features/prototypes/components/LiveryFormDrawer.svelte';
  import PrototypeFormDrawer from '#lib/features/prototypes/components/PrototypeFormDrawer.svelte';
  import {
    filterLiveries,
    filterPrototypes,
    groupByCompany,
    prototypeName
  } from '#lib/utils/prototypes.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  const prototypeLibrary = getPrototypeLibrary();

  type Tab = 'prototypes' | 'liveries';
  /** What is being edited; the item is null for a new one */
  type Editing =
    | { kind: 'prototypes'; item: PrototypeView | null }
    | { kind: 'liveries'; item: LiveryView | null };

  let tab = $state<Tab>('prototypes');
  let query = $state('');
  let companyId = $state('');
  let category = $state<RollingStockCategory | null>(null);
  let editing = $state.raw<Editing | null>(null);
  let deletion = $state.raw<{
    title: string;
    name: string;
    run: () => Promise<SafeResult<null>>;
  } | null>(null);

  const all = $derived([
    ...(prototypeLibrary.prototypes ?? []),
    ...(prototypeLibrary.liveries ?? [])
  ]);
  const companies = $derived(
    groupByCompany<PrototypeView | LiveryView>(all)
      .map((group) => ({ value: group.companyId, label: group.companyName }))
      .sort((a, b) => a.label.localeCompare(b.label))
  );
  const prototypes = $derived(
    filterPrototypes(prototypeLibrary.prototypes ?? [], { query, companyId, category })
  );
  const liveries = $derived(filterLiveries(prototypeLibrary.liveries ?? [], { query, companyId }));
  const searchLabel = $derived(tab === 'prototypes' ? m.prototypes_search() : m.liveries_search());

  const tabs = [
    { value: 'prototypes', label: m.prototypes_tab_prototypes() },
    { value: 'liveries', label: m.prototypes_tab_liveries() }
  ];
  const categories = getCategoryOptions();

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
    companyId = '';
    category = null;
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
    compact
    title={m.app_prototypes()}
    subtitle={m.app_nav_group_library()}
    description={m.prototypes_subtitle()}
  >
    {#snippet actions()}
      <Button
        variant="rusty"
        class="h-11 md:h-9"
        onclick={() => (editing = { kind: tab, item: null })}
      >
        <Plus size={18} aria-hidden="true" />
        {tab === 'prototypes' ? m.prototypes_add() : m.liveries_add()}
      </Button>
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

      <div class="flex flex-col gap-3 md:flex-row md:items-center">
        <Input
          type="search"
          class="h-11 w-full md:h-10 md:max-w-xl"
          aria-label={searchLabel}
          placeholder={searchLabel}
          bind:value={query}
        />
        <div class="w-full md:w-64">
          <SearchableSelect
            id="prototypes-company"
            options={[{ value: '', label: m.prototypes_company_all() }, ...companies]}
            bind:value={companyId}
            placeholder={m.prototypes_company_all()}
          />
        </div>
      </div>

      <TabsContent value="prototypes" class="space-y-4">
        <div
          class="flex flex-wrap gap-2"
          role="group"
          aria-label={m.rolling_stock_field_category()}
        >
          {#each categories as { id, label } (id)}
            <FilterChip
              option={{
                label,
                selected: category === id,
                onSelect: () => (category = category === id ? null : (id as RollingStockCategory))
              }}
            />
          {/each}
        </div>
        {#if prototypes.length === 0}
          {@render noResults(m.rolling_stock_prototype_no_results())}
        {:else}
          <LibraryTable
            items={prototypes}
            label={m.prototypes_tab_prototypes()}
            nameTitle={m.prototypes_class()}
            name={prototypeName}
            subtitle={(item) => item.railwayCompanyName}
            columns={[
              {
                title: m.prototypes_nickname(),
                class: 'hidden @xl:table-cell',
                value: (item) => item.friendlyName ?? null
              },
              {
                title: m.prototypes_family(),
                class: 'hidden @2xl:table-cell',
                value: (item) => item.familyCode ?? null
              },
              {
                title: m.rolling_stock_field_category(),
                class: 'hidden @3xl:table-cell',
                value: categoryLabel
              },
              {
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
          />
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
            subtitle={(item) => item.railwayCompanyName}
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
    {companyId}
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
