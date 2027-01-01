<script lang="ts" generics="K extends string">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import type { Sort } from '#lib/utils/sorting.ts';

  interface Props {
    /** What the column sorts by */
    key: K;
    label: string;
    /** The sort in use, or null when the list keeps its own order */
    sort: Sort<K> | null;
    onSort: (key: K) => void;
    class?: string;
  }

  const { key, label, sort, onSort, class: className = '' }: Props = $props();

  const direction = $derived(
    sort?.key === key ? (sort.descending ? 'descending' : 'ascending') : undefined
  );
  const Arrow = $derived(direction === 'descending' ? ArrowDown : ArrowUp);
</script>

<!-- The header of a table column that sorts by it -->
<th
  scope="col"
  class="border-b border-border px-3 text-left text-xs font-medium {className}"
  aria-sort={direction}
>
  <button
    type="button"
    class={[
      'flex min-h-11 cursor-pointer items-center gap-1 rounded-sm text-left md:min-h-9',
      direction ? 'text-foreground' : 'text-muted-foreground hover:text-foreground'
    ]}
    onclick={() => onSort(key)}
  >
    {label}
    {#if direction}
      <Arrow size={14} aria-hidden="true" />
    {/if}
  </button>
</th>
