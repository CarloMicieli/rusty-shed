<script lang="ts">
  /**
   * The search and the filters above a list: menus where there is room for them, a bottom sheet on
   * phones, and a chip for each selected option to remove it.
   */
  import Eraser from '@lucide/svelte/icons/eraser';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import X from '@lucide/svelte/icons/x';
  import * as m from '#lib/paraglide/messages.js';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Input } from '#lib/components/ui/input/index.ts';
  import type { FilterGroup } from '#lib/utils/filter-groups.ts';
  import FilterMenu from './FilterMenu.svelte';
  import FilterSheet from './FilterSheet.svelte';

  interface Props {
    query: string;
    searchLabel: string;
    groups: FilterGroup[];
    /** Whether there is something to clear, the search included */
    hasActiveFilters: boolean;
    resultCount: number;
    onClear: () => void;
  }

  let {
    query = $bindable(),
    searchLabel,
    groups,
    hasActiveFilters,
    resultCount,
    onClear
  }: Props = $props();

  let isSheetOpen = $state(false);

  const selected = $derived(
    groups.flatMap((group) =>
      group.options
        .filter((option) => option.selected)
        .map((option) => ({
          key: `${group.id}-${option.value}`,
          label: option.chip ?? option.label,
          remove: option.onSelect
        }))
    )
  );
</script>

<div class="flex flex-wrap gap-2">
  <Input
    type="search"
    class="h-11 min-w-0 flex-1 md:h-9 md:min-w-56"
    aria-label={searchLabel}
    placeholder={searchLabel}
    bind:value={query}
  />
  {#if groups.length > 0}
    <Button
      variant="outline"
      class="h-11 md:hidden"
      aria-haspopup="dialog"
      aria-expanded={isSheetOpen}
      aria-label={selected.length > 0
        ? m.collection_filters_active_aria({ count: selected.length })
        : undefined}
      onclick={() => (isSheetOpen = true)}
    >
      <SlidersHorizontal size={18} aria-hidden="true" />
      {m.collection_filters_title()}
      {#if selected.length > 0}
        <Badge variant="default">{selected.length}</Badge>
      {/if}
    </Button>
  {/if}
  <div class="hidden flex-wrap gap-2 md:flex">
    {#each groups as group (group.id)}
      <FilterMenu {group} />
    {/each}
    {#if hasActiveFilters}
      <Button variant="ghost" onclick={onClear}>
        <Eraser aria-hidden="true" />
        {m.controlpanel_clear_all()}
      </Button>
    {/if}
  </div>
</div>

{#if selected.length > 0}
  <div class="flex flex-wrap gap-2">
    {#each selected as filter (filter.key)}
      <Badge variant="default" class="gap-1.5 pr-1 pl-2.5 text-xs">
        {filter.label}
        <button
          type="button"
          onclick={filter.remove}
          class="cursor-pointer rounded-sm p-0.5 transition-colors hover:bg-background/20"
          aria-label={m.collection_remove_filter({ filter: filter.label })}
        >
          <X size={14} aria-hidden="true" />
        </button>
      </Badge>
    {/each}
  </div>
{/if}

<FilterSheet
  bind:open={isSheetOpen}
  title={m.collection_filters_title()}
  {groups}
  {hasActiveFilters}
  {resultCount}
  {onClear}
/>
