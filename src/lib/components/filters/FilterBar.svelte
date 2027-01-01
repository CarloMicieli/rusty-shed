<script lang="ts">
  /**
   * The search and the filters above a list, in the same order on every page: menus where there is
   * room for them or a bottom sheet on phones, a badge for each selected option to remove it, and
   * the categories as chips.
   */
  import type { Snippet } from 'svelte';
  import Eraser from '@lucide/svelte/icons/eraser';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import X from '@lucide/svelte/icons/x';
  import * as m from '#lib/paraglide/messages.js';
  import FilterChip from '#lib/components/FilterChip.svelte';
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
    /** How many filters to show on the button for phones; the selected options when missing */
    activeCount?: number;
    /** Always in view as chips, so they have neither a menu nor badges */
    categories?: FilterGroup;
    /** How many items the list shows, next to the categories */
    countLabel?: string;
    /** What else changes the list, such as its view */
    controls?: Snippet;
  }

  let {
    query = $bindable(),
    searchLabel,
    groups,
    hasActiveFilters,
    resultCount,
    onClear,
    activeCount,
    categories,
    countLabel,
    controls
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
  const shownCount = $derived(activeCount ?? selected.length);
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
      aria-label={shownCount > 0
        ? m.collection_filters_active_aria({ count: shownCount })
        : undefined}
      onclick={() => (isSheetOpen = true)}
    >
      <SlidersHorizontal size={18} aria-hidden="true" />
      {m.collection_filters_title()}
      {#if shownCount > 0}
        <Badge variant="default">{shownCount}</Badge>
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

{#if categories || countLabel || controls}
  <div class="flex flex-col gap-x-4 gap-y-2 md:flex-row md:items-center">
    {#if categories && categories.options.length > 0}
      <!-- One row that scrolls on phones, to leave the room to the list -->
      <div
        role="group"
        aria-label={categories.title}
        class="flex min-w-0 gap-2 max-md:overflow-x-auto max-md:p-0.5 md:flex-wrap"
      >
        {#each categories.options as option (option.value)}
          <FilterChip {option} size="bar" />
        {/each}
      </div>
    {/if}
    <div class="flex min-w-0 items-center gap-4 md:flex-1 md:shrink-0">
      {#if countLabel}
        <p class="text-sm whitespace-nowrap text-muted-foreground" aria-live="polite">
          {countLabel}
        </p>
      {/if}
      {#if controls}
        <div class="ml-auto flex min-w-0 items-center gap-4">{@render controls()}</div>
      {/if}
    </div>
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
