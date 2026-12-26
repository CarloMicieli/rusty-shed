<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import { Table, TableBody, TableCell, TableHeader, TableRow } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import type { DatabaseTableStat } from '#lib/bindings.ts';
  import { formatBytes, type DbSort, type DbSortKey } from '../utils/db-stats';

  interface Props {
    stats: DatabaseTableStat[];
    sort: DbSort;
    onSort: (key: DbSortKey) => void;
  }

  const { stats, sort, onSort }: Props = $props();

  const columns = $derived([
    { key: 'name', label: m.debug_database_column_table(), align: 'left' },
    { key: 'rows', label: m.debug_database_column_rows(), align: 'right' },
    { key: 'size', label: m.debug_database_column_size(), align: 'right' }
  ] as const);

  function size(stat: DatabaseTableStat): string {
    return stat.estimatedBytes == null
      ? '—'
      : formatBytes(stat.estimatedBytes, regionalManager.locale);
  }

  function ariaSort(key: DbSortKey): 'ascending' | 'descending' | 'none' {
    if (sort.key !== key) return 'none';
    return sort.descending ? 'descending' : 'ascending';
  }
</script>

<!-- Phones: one stacked row per table -->
<ul class="divide-y divide-border rounded-lg border border-border bg-card md:hidden">
  {#each stats as stat (stat.tableName)}
    <li class="flex items-baseline justify-between gap-3 px-3 py-3">
      <span
        class="min-w-0 truncate font-semibold {stat.rowCount === 0 ? 'text-muted-foreground' : ''}"
      >
        {stat.tableName}
      </span>
      <span class="shrink-0 font-mono text-sm text-muted-foreground tabular-nums">
        {regionalManager.formatNumber(stat.rowCount)} · {size(stat)}
      </span>
    </li>
  {/each}
</ul>

<!-- Desktop: sortable table -->
<div class="hidden overflow-hidden rounded-lg border border-border bg-card md:block">
  <Table>
    <TableHeader>
      <TableRow class="bg-background/50 hover:bg-background/50">
        {#each columns as column (column.key)}
          <th
            scope="col"
            aria-sort={ariaSort(column.key)}
            class="h-10 px-3 align-middle {column.align === 'right' ? 'text-right' : 'text-left'}"
          >
            <button
              type="button"
              class="inline-flex cursor-pointer items-center gap-1 text-[10px] font-bold tracking-widest text-muted-foreground uppercase hover:text-foreground"
              aria-label={m.debug_database_sort_by({ column: column.label })}
              onclick={() => onSort(column.key)}
            >
              {column.label}
              {#if sort.key === column.key}
                {#if sort.descending}
                  <ArrowDown size={12} aria-hidden="true" />
                {:else}
                  <ArrowUp size={12} aria-hidden="true" />
                {/if}
              {/if}
            </button>
          </th>
        {/each}
      </TableRow>
    </TableHeader>
    <TableBody>
      {#each stats as stat (stat.tableName)}
        <TableRow class="border-border hover:bg-background/50">
          <TableCell
            class="px-3 py-3 font-semibold {stat.rowCount === 0
              ? 'text-muted-foreground'
              : 'text-foreground'}"
          >
            {stat.tableName}
          </TableCell>
          <TableCell class="px-3 py-3 text-right font-mono text-sm tabular-nums">
            {regionalManager.formatNumber(stat.rowCount)}
          </TableCell>
          <TableCell
            class="px-3 py-3 text-right font-mono text-sm text-muted-foreground tabular-nums"
          >
            {size(stat)}
          </TableCell>
        </TableRow>
      {/each}
    </TableBody>
  </Table>
</div>
