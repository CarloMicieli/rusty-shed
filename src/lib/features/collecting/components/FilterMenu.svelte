<script lang="ts">
  import FilterMenu from '#lib/components/filters/FilterMenu.svelte';
  import type { FilterGroup } from '#lib/utils/filter-groups.ts';

  const { group }: { group: FilterGroup } = $props();
</script>

<FilterMenu {group} />
