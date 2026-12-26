<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import type { DbSummary } from '../utils/db-stats';
  import { formatBytes } from '../utils/db-stats';

  interface Props {
    summary: DbSummary;
  }

  const { summary }: Props = $props();

  const tiles = $derived([
    {
      id: 'tables',
      label: m.debug_summary_tables(),
      value: regionalManager.formatNumber(summary.tableCount)
    },
    {
      id: 'rows',
      label: m.debug_summary_rows(),
      value: regionalManager.formatNumber(summary.totalRows)
    },
    {
      id: 'size',
      label: m.debug_summary_size(),
      value:
        summary.totalBytes === null ? '—' : formatBytes(summary.totalBytes, regionalManager.locale)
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
