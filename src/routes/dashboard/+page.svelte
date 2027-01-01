<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import Heart from '@lucide/svelte/icons/heart';
  import ShoppingBag from '@lucide/svelte/icons/shopping-bag';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import House from '@lucide/svelte/icons/house';
  import Wrench from '@lucide/svelte/icons/wrench';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Button, Card, CardContent, Skeleton } from '#lib/components/index.ts';
  import PageHeader from '#lib/components/PageHeader.svelte';
  import AttentionList from '#lib/features/dashboard/components/AttentionList.svelte';
  import BudgetCard from '#lib/features/dashboard/components/BudgetCard.svelte';
  import CollectionStats from '#lib/features/dashboard/components/CollectionStats.svelte';
  import CollectionValue from '#lib/features/dashboard/components/CollectionValue.svelte';
  import LatestArrivals from '#lib/features/dashboard/components/LatestArrivals.svelte';
  import PreordersCard from '#lib/features/dashboard/components/PreordersCard.svelte';
  import SpendingChart from '#lib/features/dashboard/components/SpendingChart.svelte';
  import YearlySpendingChart from '#lib/features/dashboard/components/YearlySpendingChart.svelte';
  import {
    attentionItems,
    latestArrivals,
    nextPreorderDate,
    ownedItems
  } from '#lib/features/dashboard/utils/home-items.ts';
  import { getDashboardContext } from '#lib/features/dashboard/index.ts';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import { getWishlistContext } from '#lib/features/wishlists/WishlistState.svelte.ts';
  import { isPreorderedItem } from '#lib/utils/collection-item.ts';

  const ARRIVALS_SHOWN = 4;
  const ATTENTION_SHOWN = 3;

  const dashboard = getDashboardContext();
  const collectionState = getCollectionContext();
  const wishlistService = getWishlistContext();
  const drawers = getGlobalDrawers();

  const items = $derived(collectionState.rawItems);
  const isLoading = $derived(collectionState.isLoading && items.length === 0);
  // An empty home page would look as if the collection were empty
  const hasFailed = $derived(collectionState.error !== null && collectionState.collection === null);
  const arrivals = $derived(latestArrivals(items, ARRIVALS_SHOWN));
  const attention = $derived(attentionItems(items, dashboard.dueMaintenance));
  const hiddenServices = $derived(
    attention.slice(ATTENTION_SHOWN).some((item) => item.kind === 'service')
  );

  const preorderCount = $derived(items.filter(isPreorderedItem).length);

  onMount(() => {
    void dashboard.loadDueMaintenance();
    void dashboard.loadBudget();
    void dashboard.loadOtherItems();
    return drawers.onSaved('purchase', () => void dashboard.loadOtherItems());
  });

  function handleAddWishlistItem() {
    if (!wishlistService.wishlists.length) void wishlistService.fetchWishlists();
    drawers.addWishlistItem();
  }

  const linkClass =
    'text-sm font-medium text-[color:var(--primary-text,var(--primary))] hover:underline';
</script>

<svelte:head>
  <title>{m.app_name()} | {m.app_home()}</title>
</svelte:head>

{#if hasFailed}
  <Card class="border-destructive/40 bg-destructive/5">
    <CardContent class="flex flex-col items-center justify-center p-12 text-center">
      <div class="mb-4 rounded-full bg-destructive/15 p-3 text-destructive"><RefreshCw /></div>
      <h2 class="h2 font-bold">{m.errors_dashboard_title()}</h2>
      <p class="mt-2 text-muted-foreground">{m.errors_dashboard_message()}</p>
      <div class="mt-6 flex gap-4">
        <Button variant="default" size="lg" onclick={() => void collectionState.forceRefresh()}>
          {m.errors_retry_page()}
        </Button>

        <Button variant="ghost" size="lg" onclick={() => goto(resolve('/'))}>
          <House class="mr-2 h-4 w-4" />{m.errors_return_dashboard()}
        </Button>
      </div>
    </CardContent>
  </Card>
{:else}
  <div class="flex w-full max-w-none flex-col">
    <div
      class="-mx-8 -mt-8 mb-8 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden"
    >
      <PageHeader title={m.dashboard_title()} />
      <!-- Smaller screens have these under Add in the bottom bar -->
      <div class="flex flex-wrap gap-2">
        <Button onclick={() => drawers.addPurchase()}>
          <ShoppingBag aria-hidden="true" />
          {m.purchase_add()}
        </Button>
        <Button variant="outline" onclick={handleAddWishlistItem}>
          <Heart aria-hidden="true" />
          {m.actions_add_wishlist_item()}
        </Button>
        <Button variant="outline" onclick={() => drawers.logMaintenance()}>
          <Wrench aria-hidden="true" />
          {m.actions_log_maintenance()}
        </Button>
      </div>
    </div>

    <!-- Every row is as wide as the page, and its cards are equally high -->
    <div class="w-full max-w-none space-y-4">
      <section aria-labelledby="home-glance" class="space-y-4">
        <h2 id="home-glance" class="sr-only">{m.home_glance()}</h2>
        <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
          {#if isLoading}
            <Skeleton class="h-24 w-full lg:col-span-2" />
            <Skeleton class="h-24 w-full" />
          {:else}
            <div class="grid lg:col-span-2">
              <CollectionValue value={collectionState.collection?.totalValue ?? null} />
            </div>
            <PreordersCard count={preorderCount} nextDate={nextPreorderDate(items)} />
          {/if}
        </div>

        <CollectionStats
          models={isLoading ? null : ownedItems(items).length}
          others={dashboard.otherItems}
        />
        {#if dashboard.budget}
          <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
            <BudgetCard budget={dashboard.budget} />
            <SpendingChart
              spending={dashboard.budget.monthlySpending}
              currency={dashboard.budget.currency}
            />
            <YearlySpendingChart
              spending={dashboard.budget.yearlySpending}
              currency={dashboard.budget.currency}
            />
          </div>
        {/if}
      </section>

      <div class="grid grid-cols-1 gap-x-4 gap-y-10 pt-4 lg:grid-cols-3">
        <section aria-labelledby="home-arrivals" class="min-w-0 lg:col-span-2">
          <div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
            <h2 id="home-arrivals" class="text-xl font-semibold">{m.home_latest_arrivals()}</h2>
            {#if arrivals.length > 0}
              <a href={resolve('collection')} class={linkClass}>{m.home_open_collection()}</a>
            {/if}
          </div>

          {#if isLoading}
            <div class="grid grid-cols-2 gap-4 md:grid-cols-4 lg:max-xl:grid-cols-2">
              {#each { length: ARRIVALS_SHOWN }, i (i)}
                <Skeleton class="h-48 w-full" />
              {/each}
            </div>
          {:else if arrivals.length > 0}
            <LatestArrivals items={arrivals} />
          {:else}
            <Card class="border-border">
              <CardContent class="p-10 text-center">
                <p class="text-base font-semibold">{m.dashboard_empty_acquisitions()}</p>
                <p class="mt-2 mb-5 text-sm text-muted-foreground">
                  {preorderCount > 0
                    ? m.dashboard_empty_acquisitions_preorders()
                    : m.dashboard_empty_acquisitions_message()}
                </p>
                <Button onclick={() => drawers.addPurchase()}>
                  <ShoppingBag aria-hidden="true" />
                  {m.purchase_add()}
                </Button>
              </CardContent>
            </Card>
          {/if}
        </section>

        <section aria-labelledby="home-attention" class="min-w-0">
          <div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
            <h2 id="home-attention" class="text-xl font-semibold">{m.home_attention()}</h2>
            {#if hiddenServices}
              <a href={resolve('maintenance')} class={linkClass}>{m.home_attention_all()}</a>
            {/if}
          </div>
          {#if attention.length > 0}
            <AttentionList
              items={attention.slice(0, ATTENTION_SHOWN)}
              onLogService={drawers.logMaintenance}
            />
          {:else if !dashboard.dueMaintenanceFailed}
            <p class="text-muted-foreground">{m.home_attention_empty()}</p>
          {/if}
          {#if dashboard.dueMaintenanceFailed}
            <p class="mt-3 text-sm text-muted-foreground" role="status">
              {m.home_attention_error()}
            </p>
          {/if}
        </section>
      </div>
    </div>
  </div>
{/if}
