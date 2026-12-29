<script lang="ts">
  import { onDestroy } from 'svelte';
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import { Dialog } from 'bits-ui';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import type { GlobalSearchResultView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Input } from '#lib/components/ui/input/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { isSearchable, SearchState } from '../SearchState.svelte';
  import { resultPath, sourceLabel } from '../utils/search-results';

  /** The rest are on the search page */
  const MAX_SHOWN = 10;
  const DELAY_MS = 300;

  const search = new SearchState();
  const results = $derived(search.results.slice(0, MAX_SHOWN));

  let isExpanded = $state(false);
  let query = $state('');
  let showResults = $state(false);
  let overlay = $state<HTMLElement | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => clearTimeout(timer));

  /** Forgets the search, also when it has not started or ended yet */
  function clear() {
    clearTimeout(timer);
    search.reset();
    showResults = false;
    query = '';
  }

  function setExpanded(open: boolean) {
    isExpanded = open;
    clear();
  }

  /** The overlay is only for small windows, and must not hold the focus while it can't be seen */
  function closeInLargeWindow() {
    if (isExpanded && window.matchMedia('(width >= 64rem)').matches) setExpanded(false);
  }

  function handleInput(value: string) {
    if (!isSearchable(value)) clear();
    query = value;
    clearTimeout(timer);
    if (!isSearchable(value)) return;
    // Until then, what was found for the text before stays
    timer = setTimeout(() => {
      showResults = true;
      void search.search(value);
    }, DELAY_MS);
  }

  function openResult(result: GlobalSearchResultView) {
    // Loads the app again, as the page of a model doesn't notice that it is about another one
    window.location.assign(resultPath(result));
    clear();
  }

  /** Opens the page with all the results */
  function showAll() {
    const path = `${resolve('search')}?q=${encodeURIComponent(query.trim())}`;
    // The page searches again, and nothing may cover it
    clearTimeout(timer);
    search.reset();
    showResults = false;
    isExpanded = false;
    void goto(path);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && isSearchable(query)) {
      // The overlay gives the focus back to its button, which must not get this key too
      e.preventDefault();
      showAll();
    } else if (e.key === 'Escape') {
      clear();
    }
  }
</script>

<svelte:window onresize={closeInLargeWindow} />

<!-- Desktop: Inline Input -->
<div class="relative hidden w-64 items-center lg:flex xl:w-96">
  {#if search.isLoading}
    <Loader2
      class="pointer-events-none absolute left-3 z-10 animate-spin text-muted-foreground"
      size={18}
    />
  {:else}
    <Search class="pointer-events-none absolute left-3 z-10 text-muted-foreground" size={18} />
  {/if}
  <Input
    type="text"
    value={query}
    placeholder={m.app_search_placeholder()}
    aria-label={m.app_search_label()}
    class="focus:border-primary-500 rounded-full py-2 pl-10 text-sm transition-colors"
    oninput={(e) => handleInput((e.currentTarget as HTMLInputElement).value)}
    onkeydown={handleKeydown}
    onfocus={() => {
      if (results.length > 0) showResults = true;
    }}
  />

  {#if showResults}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="absolute top-full right-0 left-0 z-50 mt-1 max-h-80 overflow-y-auto rounded-xl border border-border bg-layout-surface shadow-xl"
      onmousedown={(e) => e.preventDefault()}
    >
      {#if search.isLoading}
        <div class="px-4 py-3 text-xs text-muted-foreground">{m.search_loading()}</div>
      {:else if search.error}
        <div class="px-4 py-3 text-xs text-destructive" role="alert">
          {getErrorMessage(search.error)}
        </div>
      {:else if results.length === 0}
        <div class="px-4 py-3 text-xs text-muted-foreground">{m.app_search_no_results()}</div>
      {:else}
        {#each results as result (result.itemId)}
          <button
            type="button"
            class="flex w-full items-start gap-3 px-4 py-3 text-left hover:bg-surface-hover"
            onclick={() => openResult(result)}
          >
            <div class="min-w-0 flex-1">
              <p class="line-clamp-2 text-xs font-semibold wrap-anywhere text-foreground">
                {result.displayName || result.railwayModelId}
              </p>
              <p class="truncate text-xs text-muted-foreground">
                {result.manufacturerName}
                <span class="font-mono">{result.productCode}</span> · {sourceLabel(result)}
              </p>
            </div>
          </button>
        {/each}
      {/if}
    </div>
  {/if}
</div>

<!-- Mobile: Icon Trigger + Overlay -->
<div class="lg:hidden">
  <Button
    variant="ghost"
    size="icon"
    aria-label={m.app_search_label()}
    aria-haspopup="dialog"
    aria-expanded={isExpanded}
    onclick={() => setExpanded(true)}
  >
    <Search size={20} aria-hidden="true" />
  </Button>
</div>

<Dialog.Root bind:open={() => isExpanded, setExpanded}>
  <Dialog.Portal>
    <Dialog.Content
      bind:ref={overlay}
      aria-label={m.app_search_label()}
      class="fixed inset-0 z-50 flex flex-col bg-background/95 p-4 pt-20 backdrop-blur-sm lg:hidden"
      onOpenAutoFocus={(e) => {
        // In place of the close button, which comes first
        e.preventDefault();
        overlay?.querySelector('input')?.focus();
      }}
    >
      <Dialog.Close>
        {#snippet child({ props })}
          <Button
            {...props}
            variant="ghost"
            size="icon"
            class="absolute top-4 right-4"
            aria-label={m.common_close()}
          >
            <X size={24} aria-hidden="true" />
          </Button>
        {/snippet}
      </Dialog.Close>
      <div class="relative w-full">
        <Search class="absolute top-1/2 left-4 -translate-y-1/2 text-muted-foreground" size={20} />
        <Input
          type="text"
          value={query}
          placeholder={m.app_search_mobile_placeholder()}
          aria-label={m.app_search_label()}
          class="border-primary-500 rounded-xl py-4 pl-12 text-lg shadow-xl"
          oninput={(e) => handleInput((e.currentTarget as HTMLInputElement).value)}
          onkeydown={handleKeydown}
        />
      </div>

      {#if search.isLoading}
        <div class="mt-8 text-center text-sm tracking-widest text-muted-foreground uppercase">
          {m.search_loading()}
        </div>
      {:else if search.error}
        <div class="mt-8 text-center text-sm text-destructive" role="alert">
          {getErrorMessage(search.error)}
        </div>
      {:else if results.length > 0}
        <div class="mt-4 min-h-0 space-y-2 overflow-y-auto overscroll-contain">
          {#each results as result (result.itemId)}
            <button
              type="button"
              class="flex w-full items-start gap-3 rounded-lg border border-border bg-card px-4 py-3 text-left"
              onclick={() => openResult(result)}
            >
              <div class="min-w-0 flex-1">
                <p class="line-clamp-3 text-sm font-semibold wrap-anywhere text-foreground">
                  {result.displayName || result.railwayModelId}
                </p>
                <p class="truncate text-xs text-muted-foreground">
                  {result.manufacturerName}
                  <span class="font-mono">{result.productCode}</span> · {sourceLabel(result)}
                </p>
              </div>
            </button>
          {/each}
        </div>
        <!-- Outside the list, so that it's visible wherever the list is scrolled to -->
        {#if search.total > results.length}
          <Button variant="outline" class="mt-4 w-full shrink-0" onclick={showAll}>
            {m.search_show_all({ count: search.total })}
          </Button>
        {/if}
      {:else if showResults}
        <div class="mt-8 text-center text-sm text-muted-foreground">
          {m.app_search_no_results()}
        </div>
      {:else}
        <div class="mt-8 text-center text-sm tracking-widest text-muted-foreground uppercase">
          {m.app_search_instruction()}
        </div>
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
