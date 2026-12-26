<script lang="ts">
  import type { RecordCounts } from '#lib/bindings.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import { recordCountLines, totalRecords } from '../utils/record-counts';

  interface Props {
    title: string;
    counts: RecordCounts;
    hint?: string;
    highlighted?: boolean;
  }

  const { title, counts, hint, highlighted = false }: Props = $props();

  const numberFormat = $derived(new Intl.NumberFormat(regionalManager.locale));
  const lines = $derived(recordCountLines(counts));
</script>

<section
  class={[
    'rounded-lg border bg-card p-4',
    highlighted ? 'border-primary/50 bg-primary/5' : 'border-border'
  ]}
>
  <h3 class="text-sm font-medium text-muted-foreground">{title}</h3>
  <p class="text-3xl font-semibold text-foreground tabular-nums">
    {numberFormat.format(totalRecords(counts))}
  </p>
  {#if hint}<p class="text-sm text-muted-foreground">{hint}</p>{/if}
  {#if lines.length > 0}
    <dl class="mt-3 space-y-1 border-t border-border pt-3 text-sm">
      {#each lines as line (line.key)}
        <div class="flex justify-between gap-4">
          <dt class="text-muted-foreground">{line.label}</dt>
          <dd class="tabular-nums">{numberFormat.format(line.count)}</dd>
        </div>
      {/each}
    </dl>
  {/if}
</section>
