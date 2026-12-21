<script lang="ts">
  import { onMount } from 'svelte';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import { Button, PageHeader, Skeleton } from '$lib/components';
  import FilterChip from '$lib/features/collection/components/FilterChip.svelte';
  import DatabaseTablesList from '$lib/features/debug/components/DatabaseTablesList.svelte';
  import DebugSummary from '$lib/features/debug/components/DebugSummary.svelte';
  import LogViewer from '$lib/features/debug/components/LogViewer.svelte';
  import { DebugState } from '$lib/features/debug/DebugState.svelte';
  import { logLevelLabel } from '$lib/features/debug/utils/log-level-label';
  import * as m from '$lib/paraglide/messages.js';

  const debug = new DebugState();

  onMount(() => {
    void debug.load();
  });
</script>

<svelte:head>
  <title>{m.app_name()} | {m.app_debug()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.debug_heading()}
      subtitle={m.debug_subtitle()}
      description={m.debug_description()}
    >
      {#snippet actions()}
        <Button
          variant="outline"
          class="h-11 md:h-9"
          onclick={() => void debug.load()}
          disabled={debug.statsLoading || debug.logsLoading}
        >
          <RefreshCw size={16} aria-hidden="true" />
          {m.debug_refresh_all()}
        </Button>
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-6 pt-6">
    {#if !debug.statsLoading && !debug.statsError}
      <DebugSummary summary={debug.summary} />
    {/if}

    <div class="grid gap-6 xl:grid-cols-[minmax(0,1.2fr)_minmax(0,0.8fr)]">
      <section class="space-y-4" aria-labelledby="debug-logs-title">
        <div>
          <h2 id="debug-logs-title" class="font-bebas text-2xl tracking-widest uppercase">
            {m.debug_logs_title()}
          </h2>
          <p class="text-sm text-muted-foreground">{m.debug_logs_description()}</p>
        </div>
        <LogViewer
          entries={debug.filteredLogs}
          totalCount={debug.logs.length}
          query={debug.query}
          hasFilters={debug.hasFilters}
          loading={debug.logsLoading}
          error={debug.logsError}
          onQuery={(query) => debug.setQuery(query)}
          onClearFilters={() => debug.clearFilters()}
          onRefresh={() => void debug.loadLogs()}
        >
          {#snippet filters()}
            {#if debug.levelOptions.length > 0}
              <div
                role="group"
                aria-label={m.debug_logs_filter_label()}
                class="flex flex-wrap gap-2"
              >
                {#each debug.levelOptions as option (option.level)}
                  <FilterChip
                    option={{
                      value: option.level,
                      label: logLevelLabel(option.level),
                      count: option.count,
                      selected: option.selected,
                      onSelect: () => debug.toggleLevel(option.level)
                    }}
                  />
                {/each}
              </div>
            {/if}
          {/snippet}
        </LogViewer>
      </section>

      <section class="space-y-4" aria-labelledby="debug-database-title">
        <div>
          <h2 id="debug-database-title" class="font-bebas text-2xl tracking-widest uppercase">
            {m.debug_database_title()}
          </h2>
          <p class="text-sm text-muted-foreground">{m.debug_database_description()}</p>
        </div>

        {#if debug.statsLoading && debug.stats.length === 0}
          <div class="space-y-3" role="status" aria-label={m.debug_loading()}>
            {#each { length: 5 } as _item, index (index)}
              <Skeleton class="h-10 w-full" />
            {/each}
          </div>
        {:else if debug.statsError}
          <div
            class="space-y-3 rounded-lg border border-destructive/30 bg-destructive/10 p-6"
            role="alert"
          >
            <p class="font-semibold text-destructive">{debug.statsError}</p>
            <Button variant="default" onclick={() => void debug.loadStats()}>
              {m.errors_retry_page()}
            </Button>
          </div>
        {:else if debug.stats.length === 0}
          <div class="rounded-lg border border-white/10 bg-black/20 p-6">
            <p class="text-sm text-muted-foreground">{m.debug_database_empty()}</p>
          </div>
        {:else}
          <DatabaseTablesList
            stats={debug.sortedStats}
            sort={debug.sort}
            onSort={(key) => debug.toggleSort(key)}
          />
        {/if}
      </section>
    </div>
  </div>
</div>
