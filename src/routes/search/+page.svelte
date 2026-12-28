<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { page, navigating } from '$app/state';
  import { goto } from '$app/navigation';
  import * as m from '#lib/paraglide/messages.js';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { isSearchable, SearchState } from '#lib/features/search/SearchState.svelte.ts';
  import SearchResultCard from '#lib/features/search/components/SearchResultCard.svelte';
  import SearchEmptyState from '#lib/features/search/components/SearchEmptyState.svelte';
  import { resultPath } from '#lib/features/search/utils/search-results.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';

  const search = new SearchState();

  /** Current query from URL */
  const query = $derived((page.url.searchParams.get('q') ?? '').trim());

  $effect(() => {
    const text = query;
    untrack(() => void search.search(text));
  });

  let list = $state<HTMLOListElement>();

  async function showMore() {
    const shown = search.results.length;
    await search.loadMore();
    await tick();
    // The button may be gone, and the new results start here
    if (search.results.length > shown) list?.querySelectorAll('button')[shown]?.focus();
  }

  const isNavigating = $derived(!!navigating.to);
</script>

<svelte:head>
  <title>{m.search_page_title()}</title>
</svelte:head>

<div class="w-full max-w-full px-4 py-8">
  <!-- Page header -->
  <header class="mb-6">
    {#if query}
      <h1 class="text-xl font-semibold text-foreground">
        {m.search_results_for({ query })}
      </h1>
      {#if !search.isLoading && !isNavigating && search.results.length > 0}
        <p class="mt-1 text-sm text-muted-foreground">
          {m.search_result_count({ count: search.total })}
        </p>
      {/if}
    {:else}
      <h1 class="text-xl font-semibold text-foreground">{m.search_page_title()}</h1>
      <p class="mt-1 text-sm text-muted-foreground">{m.search_min_length_hint()}</p>
    {/if}
  </header>

  <!-- Loading state -->
  {#if search.isLoading || isNavigating}
    <div class="flex items-center justify-center py-16">
      <Loader2 class="animate-spin text-primary" size={32} />
      <span class="ml-3 text-sm text-muted-foreground">{m.search_loading()}</span>
    </div>

    <!-- Error state -->
  {:else if search.error}
    <div class="space-y-4 py-8 text-center" role="alert">
      <p class="text-sm text-destructive">{getErrorMessage(search.error)}</p>
      <Button variant="outline" onclick={() => void search.search(query)}>
        {m.maintenance_error_retry()}
      </Button>
    </div>

    <!-- Results -->
  {:else if search.results.length > 0}
    <ol bind:this={list} class="space-y-2">
      {#each search.results as result (result.itemId)}
        <li>
          <SearchResultCard {result} onclick={() => void goto(resultPath(result))} />
        </li>
      {/each}
    </ol>
    {#if search.hasMore}
      <div class="mt-6 flex flex-col items-center gap-3">
        <p class="text-sm text-muted-foreground">
          {m.search_results_shown({ shown: search.results.length, total: search.total })}
        </p>
        {#if search.moreError}
          <p class="text-sm text-destructive" role="alert">{getErrorMessage(search.moreError)}</p>
        {/if}
        <Button variant="outline" onclick={showMore} disabled={search.isLoadingMore}>
          {search.isLoadingMore ? m.search_loading() : m.search_show_more()}
        </Button>
      </div>
    {/if}

    <!-- Empty state (only shown after a real search) -->
  {:else if isSearchable(query)}
    <SearchEmptyState {query} />
  {/if}
</div>
