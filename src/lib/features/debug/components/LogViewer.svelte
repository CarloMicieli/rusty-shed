<script lang="ts">
  import Copy from '@lucide/svelte/icons/copy';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import type { Snippet } from 'svelte';
  import { Button, Input, Skeleton } from '#lib/components/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { logLevelLabel } from '../utils/log-level-label';
  import type { LogEntry, LogLevel } from '../utils/log-lines';

  interface Props {
    entries: LogEntry[];
    totalCount: number;
    /** Level filters, rendered by the page */
    filters?: Snippet;
    query: string;
    hasFilters: boolean;
    loading: boolean;
    error: string | null;
    onQuery: (query: string) => void;
    onClearFilters: () => void;
    onRefresh: () => void;
  }

  const {
    entries,
    totalCount,
    filters,
    query,
    hasFilters,
    loading,
    error,
    onQuery,
    onClearFilters,
    onRefresh
  }: Props = $props();

  const levelClasses: Record<LogLevel, string> = {
    error: 'bg-destructive/15 text-destructive',
    warn: 'bg-amber-500/15 text-amber-500',
    info: 'bg-muted text-muted-foreground',
    debug: 'bg-muted/50 text-muted-foreground',
    trace: 'bg-muted/50 text-muted-foreground',
    unknown: 'bg-muted/50 text-muted-foreground'
  };

  async function copyVisible() {
    try {
      // Oldest first reads naturally when pasted into a bug report
      await navigator.clipboard.writeText(
        [...entries]
          .reverse()
          .map((entry) => entry.raw)
          .join('\n')
      );
      toaster.success(m.debug_logs_copied());
    } catch {
      toaster.error(m.debug_logs_copy_failed());
    }
  }
</script>

<div class="space-y-4">
  <div class="flex flex-wrap items-center gap-2">
    <Input
      type="search"
      class="h-11 min-w-0 flex-1 md:h-9 md:max-w-sm"
      aria-label={m.debug_logs_search_placeholder()}
      placeholder={m.debug_logs_search_placeholder()}
      value={query}
      oninput={(event) => onQuery(event.currentTarget.value)}
    />
    <Button variant="outline" class="h-11 md:h-9" onclick={onRefresh} disabled={loading}>
      <RefreshCw size={16} aria-hidden="true" />
      {m.debug_logs_refresh()}
    </Button>
    <Button
      variant="outline"
      class="h-11 md:h-9"
      onclick={copyVisible}
      disabled={entries.length === 0}
    >
      <Copy size={16} aria-hidden="true" />
      {m.debug_logs_copy()}
    </Button>
  </div>

  {@render filters?.()}

  {#if loading && totalCount === 0}
    <div class="space-y-2" role="status" aria-label={m.debug_loading()}>
      {#each { length: 8 } as _item, index (index)}
        <Skeleton class="h-5 w-full" />
      {/each}
    </div>
  {:else if error}
    <div
      class="space-y-3 rounded-lg border border-destructive/30 bg-destructive/10 p-6"
      role="alert"
    >
      <p class="font-semibold text-destructive">{error}</p>
      <Button variant="default" onclick={onRefresh}>{m.errors_retry_page()}</Button>
    </div>
  {:else if totalCount === 0}
    <div class="rounded-lg border border-white/10 bg-black/20 p-6">
      <p class="font-mono text-sm text-muted-foreground">{m.debug_logs_empty()}</p>
    </div>
  {:else}
    <p class="text-sm text-muted-foreground" aria-live="polite">
      {m.debug_logs_result_count({ count: entries.length })}
    </p>

    {#if entries.length === 0}
      <div
        class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
      >
        <p class="font-semibold">{m.debug_logs_no_results()}</p>
        {#if hasFilters}
          <Button variant="outline" onclick={onClearFilters}>
            {m.collection_clear_filters()}
          </Button>
        {/if}
      </div>
    {:else}
      <ol
        class="max-h-[32rem] overflow-y-auto rounded-lg border border-white/10 bg-black/20 font-mono"
      >
        {#each entries as entry (entry.id)}
          <li class="flex flex-col gap-1 border-b border-border/60 px-3 py-2 last:border-b-0">
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
              <span
                class="rounded-sm px-1.5 py-0.5 font-semibold tracking-wider uppercase {levelClasses[
                  entry.level
                ]}"
              >
                {logLevelLabel(entry.level)}
              </span>
              {#if entry.time}
                <time
                  class="text-muted-foreground tabular-nums"
                  datetime="{entry.date}T{entry.time}"
                >
                  {entry.time}
                </time>
              {/if}
              {#if entry.shortTarget}
                <span class="min-w-0 truncate text-muted-foreground" title={entry.target}>
                  {entry.shortTarget}
                </span>
              {/if}
            </div>
            <pre
              class="text-sm break-words whitespace-pre-wrap text-foreground">{entry.message}</pre>
          </li>
        {/each}
      </ol>
    {/if}
  {/if}
</div>
