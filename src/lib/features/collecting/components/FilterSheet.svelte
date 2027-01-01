<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import FilterSheet from '#lib/components/filters/FilterSheet.svelte';
  import { buildFilterGroups, type FilterGroupsProps } from '../utils/filter-groups';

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

<FilterSheet
  bind:open
  title={m.collection_filter_sheet_title()}
  groups={buildFilterGroups(groups)}
  {hasActiveFilters}
  {resultCount}
  {onClear}
/>
