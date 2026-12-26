<script lang="ts">
  import Eraser from '@lucide/svelte/icons/eraser';
  import * as m from '#lib/paraglide/messages.js';
  import BottomSheet from '#lib/components/BottomSheet.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import type { FilterGroupsProps } from '../utils/filter-groups';
  import FilterGroups from './FilterGroups.svelte';

  interface Props extends FilterGroupsProps {
    open: boolean;
    hasActiveFilters: boolean;
    resultCount: number;
    onClear: () => void;
  }

  let {
    open = $bindable(false),
    hasActiveFilters,
    resultCount,
    onClear,
    ...groups
  }: Props = $props();
</script>

<BottomSheet bind:open title={m.collection_filter_sheet_title()} class="md:hidden">
  <FilterGroups {...groups} touch />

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
