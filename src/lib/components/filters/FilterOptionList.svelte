<script lang="ts" module>
  /** A list with more options than this gets a search field */
  export const LONG_LIST = 12;
</script>

<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import type { FilterGroup } from '#lib/utils/filter-groups.ts';
  import { searchOptions } from '#lib/utils/search-options.ts';

  interface Props {
    group: FilterGroup;
    /** Larger targets and text for touch screens */
    touch?: boolean;
  }

  const { group, touch = false }: Props = $props();
  const uid = $props.id();

  let search = $state('');

  const shown = $derived(searchOptions(group.options, search));
  const searchLabel = $derived(`${group.title}: ${m.searchable_select_search_placeholder()}`);
</script>

{#if group.options.length > LONG_LIST}
  <div class="p-1 pb-2">
    <input
      type="text"
      aria-label={searchLabel}
      placeholder={m.searchable_select_search_placeholder()}
      class={[
        'w-full rounded-sm border border-border bg-background px-2 text-foreground outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-ring',
        touch ? 'h-11 text-base' : 'h-8 text-sm'
      ]}
      bind:value={search}
    />
  </div>
{/if}
<fieldset class={['overflow-y-auto', touch ? 'max-h-60' : 'max-h-64']}>
  <legend class="sr-only">{group.title}</legend>
  {#each shown as option (option.value)}
    <label
      class={[
        'flex cursor-pointer items-center gap-3 rounded-sm px-2 hover:bg-accent has-focus-visible:ring-2 has-focus-visible:ring-ring has-focus-visible:ring-inset',
        touch ? 'min-h-11 text-base' : 'min-h-9 text-sm'
      ]}
    >
      <input
        type="checkbox"
        name="{uid}-{group.id}"
        class="size-4 shrink-0 accent-primary outline-none"
        checked={option.selected}
        onchange={option.onSelect}
      />
      <span class="min-w-0 flex-1 truncate">{option.label}</span>
      {#if option.count !== undefined}
        <span class="text-muted-foreground tabular-nums">{option.count}</span>
      {/if}
    </label>
  {:else}
    <p class="px-2 py-3 text-sm text-muted-foreground" role="status">
      {m.app_search_no_results()}
    </p>
  {/each}
</fieldset>
