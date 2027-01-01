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
  import CollectionStats from '#lib/features/dashboard/components/CollectionStats.svelte';
  import CollectionValue from '#lib/features/dashboard/components/CollectionValue.svelte';
  import LatestArrivals from '#lib/features/dashboard/components/LatestArrivals.svelte';
  import SpendingChart from '#lib/features/dashboard/components/SpendingChart.svelte';
  import StatTile from '#lib/features/dashboard/components/StatTile.svelte';
  import YearlySpendingChart from '#lib/features/dashboard/components/YearlySpendingChart.svelte';
  import {
    attentionItems,
    latestArrivals,
    ownedItems
  } from '#lib/features/dashboard/utils/home-items.ts';
  import { getDashboardContext } from '#lib/features/dashboard/index.ts';
  import { getCollectionContext } from '#lib/features/collecting/index.ts';
  import { getWishlistContext } from '#lib/features/wishlists/WishlistState.svelte.ts';
  import { isPreorderedItem } from '#lib/utils/collection-item.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';

  const ARRIVALS_SHOWN = 4;
  const ATTENTION_SHOWN = 5;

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

  const budgetLeft = $derived.by(() => {
    const { budget } = dashboard;
    if (budget?.remainingAmount == null) return null;
    const format = (amount: number) => regionalManager.formatCurrencyWith(amount, budget.currency);
    return {
      value: format(budget.remainingAmount),
      note:
        budget.totalAvailable == null
          ? undefined
          : m.home_budget_of({ amount: format(budget.totalAvailable) })
    };
  });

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
    <div class="-mx-8 -mt-8 mb-8 border-b border-border bg-card/50 px-6 py-4 max-lg:hidden">
      <PageHeader
        title={m.dashboard_title()}
        subtitle={m.dashboard_subtitle()}
        description={m.dashboard_description()}
      />
      <!-- Smaller screens have these under Add in the bottom bar -->
      <div class="mt-4 flex flex-wrap gap-2">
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

    <div class="w-full max-w-none space-y-10">
      {#if isLoading}
        <Skeleton class="h-16 w-56" />
      {:else}
        <CollectionValue value={collectionState.collection?.totalValue ?? null} />
      {/if}

      <section aria-labelledby="home-glance">
        <h2 id="home-glance" class="mb-4 text-xl font-semibold">{m.home_glance()}</h2>
        <div class="space-y-4">
          <CollectionStats
            models={isLoading ? null : ownedItems(items).length}
            others={dashboard.otherItems}
          />
          {#if preorderCount > 0 || budgetLeft}
            <dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
              {#if preorderCount > 0}
                <StatTile
                  label={m.home_preorders()}
                  value={regionalManager.formatNumber(preorderCount)}
                />
              {/if}
              {#if budgetLeft}
                <StatTile label={m.home_budget_left()} {...budgetLeft} />
              {/if}
            </dl>
          {/if}
          {#if dashboard.budget}
            <!-- The charts are as high as each other, side by side or not -->
            <div
              class="grid w-full max-w-230 auto-rows-fr grid-cols-[repeat(auto-fit,minmax(min(100%,18rem),1fr))] gap-6"
            >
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
        </div>
      </section>

      <section aria-labelledby="home-arrivals">
        <div class="mb-4 flex items-baseline justify-between gap-4">
          <h2 id="home-arrivals" class="text-xl font-semibold">{m.home_latest_arrivals()}</h2>
          {#if arrivals.length > 0}
            <a href={resolve('collection')} class={linkClass}>{m.home_open_collection()}</a>
          {/if}
        </div>

        {#if isLoading}
          <div class="grid grid-cols-2 gap-4 md:grid-cols-4">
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

      <section aria-labelledby="home-attention">
        <div class="mb-4 flex items-baseline justify-between gap-4">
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
{/if}
