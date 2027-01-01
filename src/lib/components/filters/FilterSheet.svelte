<script lang="ts">
  import Eraser from '@lucide/svelte/icons/eraser';
  import * as m from '#lib/paraglide/messages.js';
  import BottomSheet from '#lib/components/BottomSheet.svelte';
  import FilterChip from '#lib/components/FilterChip.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import type { FilterGroup } from '#lib/utils/filter-groups.ts';
  import FilterOptionList, { LONG_LIST } from './FilterOptionList.svelte';

  interface Props {
    open: boolean;
    title: string;
    groups: FilterGroup[];
    hasActiveFilters: boolean;
    resultCount: number;
    onClear: () => void;
  }

  let {
    open = $bindable(false),
    title,
    groups,
    hasActiveFilters,
    resultCount,
    onClear
  }: Props = $props();

  const uid = $props.id();
</script>

<BottomSheet bind:open {title} class="md:hidden">
  {#each groups as group (group.id)}
    <section role="group" aria-labelledby="{uid}-{group.id}" class="py-3">
      <p id="{uid}-{group.id}" class="mb-2 text-base font-medium">{group.title}</p>
      {#if group.options.length > LONG_LIST}
        <FilterOptionList {group} touch />
      {:else}
        <div class="flex flex-wrap gap-2">
          {#each group.options as option (option.value)}
            <FilterChip {option} size="touch" />
          {/each}
        </div>
      {/if}
    </section>
  {/each}

  {#snippet footer()}
    <Button variant="outline" class="h-12" disabled={!hasActiveFilters} onclick={onClear}>
      <Eraser aria-hidden="true" />
      {m.controlpanel_clear_all()}
    </Button>
    <Button class="h-12 flex-1" onclick={() => (open = false)}>
      <span aria-live="polite">{m.collection_filters_show_results({ count: resultCount })}</span>
    </Button>
  {/snippet}
</BottomSheet>
