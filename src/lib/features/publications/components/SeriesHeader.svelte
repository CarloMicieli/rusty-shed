<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Plus from '@lucide/svelte/icons/plus';
  import type { MagazineSeriesView, MissingIssues } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { missingLabel } from '../utils/publications';

  interface Props {
    series: MagazineSeriesView;
    /** How many of its issues are listed */
    count: number;
    onRename: () => void;
    onAddMissing: (missing: MissingIssues) => void;
  }

  const { series, count, onRename, onAddMissing }: Props = $props();
</script>

<div class="space-y-2">
  <div class="flex items-center gap-2">
    <h2 class="text-lg font-semibold wrap-anywhere">
      {series.name}
      <span class="ml-1 text-sm font-normal text-muted-foreground tabular-nums">{count}</span>
    </h2>
    <Button
      variant="ghost"
      size="icon"
      class="size-11 shrink-0 md:size-9"
      aria-label={`${m.publications_series_rename()}: ${series.name}`}
      title={m.publications_series_rename()}
      onclick={onRename}
    >
      <Pencil size={16} aria-hidden="true" />
    </Button>
  </div>
  {#if series.missing.length > 0}
    <div class="flex flex-wrap items-center gap-2">
      <span class="text-sm text-muted-foreground">{m.publications_missing()}</span>
      {#each series.missing as missing (`${missing.year}-${missing.from}`)}
        <Button
          variant="outline"
          class="h-11 border-dashed font-mono md:h-8"
          aria-label={m.publications_missing_add({ issues: missingLabel(missing) })}
          onclick={() => onAddMissing(missing)}
        >
          <Plus size={14} aria-hidden="true" />
          {missingLabel(missing)}
        </Button>
      {/each}
    </div>
  {/if}
</div>
