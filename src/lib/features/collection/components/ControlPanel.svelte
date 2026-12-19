<script lang="ts">
  /** @deprecated The collection screen now uses FilterMenu and FilterChip above the results */
  import X from '@lucide/svelte/icons/x';
  import * as m from '$lib/paraglide/messages.js';
  import type { FilterGroupsProps } from '../utils/filter-groups';
  import FilterGroups from './FilterGroups.svelte';

  interface Props extends FilterGroupsProps {
    hasActiveFilters: boolean;
    onClear?: () => void;
    onToggleSidebar?: () => void;
  }

  const { hasActiveFilters, onClear, onToggleSidebar, ...groups }: Props = $props();
</script>

<div class="flex h-full flex-col bg-layout-surface">
  <!-- Header -->
  <div
    class="flex flex-shrink-0 items-center justify-between border-b border-layout-border px-4 py-3"
  >
    <span
      class="text-[10px] font-semibold tracking-widest whitespace-nowrap text-muted-foreground uppercase"
    >
      {m.collection_filters_title()}
    </span>
    <div class="flex items-center gap-2">
      {#if hasActiveFilters}
        <button
          type="button"
          class="rounded px-2 py-0.5 text-[10px] font-medium tracking-wide text-muted-foreground uppercase transition-colors hover:bg-primary/15 hover:text-primary"
          onclick={onClear}
        >
          {m.controlpanel_clear_all()}
        </button>
      {/if}
      <button
        type="button"
        class="rounded p-1 text-muted-foreground transition-colors hover:text-primary"
        onclick={onToggleSidebar}
        title={m.collection_toggle_filters_title()}
      >
        <X size={14} />
      </button>
    </div>
  </div>

  <!-- Scrollable filter sections -->
  <div class="flex-1 overflow-y-auto">
    <FilterGroups {...groups} />
  </div>
</div>
