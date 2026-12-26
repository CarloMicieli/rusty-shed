<script lang="ts">
  import { getLocale } from '#lib/paraglide/runtime.js';
  import * as m from '#lib/paraglide/messages.js';
  import type { DbSummary } from '../utils/db-stats';
  import { formatBytes } from '../utils/db-stats';

  interface Props {
    summary: DbSummary;
  }

  const { summary }: Props = $props();

  const locale = $derived(getLocale());
  const tiles = $derived([
    {
      id: 'tables',
      label: m.debug_summary_tables(),
      value: summary.tableCount.toLocaleString(locale)
    },
    { id: 'rows', label: m.debug_summary_rows(), value: summary.totalRows.toLocaleString(locale) },
    {
      id: 'size',
      label: m.debug_summary_size(),
      value: summary.totalBytes === null ? '—' : formatBytes(summary.totalBytes, locale)
    }
  ]);
</script>

<dl class="grid grid-cols-3 gap-3 md:gap-4">
  {#each tiles as tile (tile.id)}
    <div class="card gauge-frame min-w-0 p-3 ring-1 ring-border/40 md:p-4">
      <dt class="truncate text-xs tracking-widest text-muted-foreground uppercase">{tile.label}</dt>
      <dd class="mt-1 truncate font-mono text-xl text-foreground tabular-nums md:text-3xl">
        {tile.value}
      </dd>
    </div>
  {/each}
</dl>
