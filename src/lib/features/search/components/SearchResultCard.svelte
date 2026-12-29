<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import Heart from '@lucide/svelte/icons/heart';
  import type { GlobalSearchResultView } from '#lib/bindings.ts';
  import { sourceLabel } from '../utils/search-results';

  interface Props {
    /** The search result to display. */
    result: GlobalSearchResultView;
    /** Called when the user clicks the card. */
    onclick?: () => void;
  }

  const { result, onclick }: Props = $props();

  const isCollection = $derived(result.source === 'collection');
</script>

<button
  type="button"
  class="flex w-full cursor-pointer items-center gap-4 rounded-xl border border-border bg-layout-surface px-4 py-3 text-left transition-colors hover:border-primary hover:bg-surface-hover"
  {onclick}
  aria-label="{result.displayName} — {sourceLabel(result)}"
>
  <!-- Source icon -->
  <div
    class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-border bg-card"
  >
    {#if isCollection}
      <BookOpen class="text-[color:var(--primary-text,var(--primary))]" size={18} />
    {:else}
      <Heart class="text-rose-600" size={18} />
    {/if}
  </div>

  <!-- In small windows the badge is below the text, which needs the space to tell the models apart -->
  <div class="flex min-w-0 flex-1 flex-col items-start gap-2 sm:flex-row sm:items-center sm:gap-4">
    <div class="w-full min-w-0 sm:flex-1">
      <p class="line-clamp-3 text-sm font-semibold wrap-anywhere text-foreground sm:line-clamp-2">
        {result.displayName || result.railwayModelId}
      </p>
      <p class="truncate text-xs text-muted-foreground">
        {result.manufacturerName}
        <span class="font-mono">{result.productCode}</span>
      </p>
    </div>

    <!-- Source badge -->
    <span
      class="shrink-0 rounded-full px-2.5 py-0.5 text-xs font-medium text-foreground {isCollection
        ? 'bg-primary/15'
        : 'bg-rose-500/15'}"
    >
      {sourceLabel(result)}
    </span>
  </div>
</button>
