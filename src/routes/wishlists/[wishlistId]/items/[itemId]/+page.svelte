<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import * as m from '#lib/paraglide/messages.js';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import { getCollectionContext, toRailwayModel } from '#lib/features/collecting/index.ts';
  import DetailBackLink from '#lib/components/DetailBackLink.svelte';
  import { RailwayModelCard } from '#lib/features/catalog/index.ts';
  import WishlistItemSidebar from '#lib/features/wishlists/components/WishlistItemSidebar.svelte';
  import TrackPriceDrawer from '#lib/features/wishlists/components/TrackPriceDrawer.svelte';
  import PurchaseDialog from '#lib/features/wishlists/components/PurchaseDialog.svelte';
  import { createSellerOptions } from '#lib/features/wishlists/FormOptions.svelte.ts';
  import { WishlistItemState } from '#lib/features/wishlists/WishlistItemState.svelte.ts';
  import { toaster } from '#lib/toaster.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import type { Currency, Seller } from '#lib/bindings.ts';

  const collectionState = getCollectionContext();

  const wishlistId = page.params.wishlistId as string;
  const itemId = page.params.itemId as string;

  const itemState = new WishlistItemState(wishlistId, itemId);
  const sellers = createSellerOptions();

  const wishlistName = $derived(itemState.wishlistName);
  const wishlistItem = $derived(itemState.item);
  const model = $derived(itemState.model);
  let loading = $state(true);
  let purchaseDialogOpen = $state(false);
  let trackPriceOpen = $state(false);

  const backView = $derived.by(() => {
    const view = page.url.searchParams.get('view');
    return view === 'table' || view === 'grid' ? view : null;
  });

  const backQuery = $derived.by(() => {
    return backView ? { view: backView } : undefined;
  });

  // Wide windows have room for the panel beside the model; on phones it goes
  // after the name and main facts, before the rolling stock
  const isWide = new MediaQuery('min-width: 1024px');

  const displayModel = $derived(model ? toRailwayModel(model) : null);

  /** Loads the item again. A failure keeps the one on screen, so it needs a message. */
  async function reload() {
    await itemState.load();
    if (itemState.error) toaster.error(getErrorMessage(itemState.error));
  }

  function handlePurchased() {
    purchaseDialogOpen = false;
    void collectionState.forceRefresh();
    void reload();
  }

  async function loadSellers() {
    await sellers.load();
    if (sellers.hasFailed) toaster.error(m.wishlist_price_error_load_sellers());
  }

  function handleSellerCreated(seller: Seller) {
    sellers.add({ ...seller, isSystemSeeded: false, isFavourite: false, usageCount: 0 });
  }

  onMount(async () => {
    void loadSellers();
    await itemState.load();
    loading = false;
  });
</script>

<svelte:head>
  <title>
    {wishlistItem ? `${wishlistName} — ${m.app_wishlists()}` : m.app_wishlists()}
  </title>
</svelte:head>

{#snippet panel()}
  {#if wishlistItem}
    <WishlistItemSidebar
      item={wishlistItem}
      {wishlistId}
      {wishlistName}
      defaultCurrency={settingsState.settings.currency as Currency}
      onUpdate={() => void reload()}
      sellers={sellers.items}
      onPurchase={() => (purchaseDialogOpen = true)}
      onTrackPrice={() => (trackPriceOpen = true)}
    />
  {/if}
{/snippet}

{#if loading}
  <div class="flex h-64 items-center justify-center">
    <div class="flex flex-col items-center gap-3">
      <div
        class="h-8 w-8 animate-spin rounded-full border-2 border-primary border-t-transparent"
      ></div>
      <p class="text-sm text-muted-foreground">{m.wishlist_item_loading()}</p>
    </div>
  </div>
{:else if itemState.isMissing}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{m.wishlist_item_not_found()}</p>
    <p class="text-sm text-muted-foreground">{m.wishlist_item_not_found_message()}</p>
    <DetailBackLink
      path="/wishlists"
      ariaLabel={m.wishlist_item_back()}
      query={backQuery}
      toOrigin
    />
  </div>
{:else if itemState.error && !wishlistItem}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{getErrorMessage(itemState.error)}</p>
    <DetailBackLink
      path="/wishlists"
      ariaLabel={m.wishlist_item_back()}
      query={backQuery}
      toOrigin
    />
  </div>
{:else if wishlistItem}
  <div class="w-full max-w-full">
    <DetailBackLink
      path="/wishlists"
      ariaLabel={m.wishlist_item_back()}
      query={backQuery}
      toOrigin
      class="mb-4"
    />

    <div class="flex items-start gap-4">
      {#if displayModel}
        <div class="min-w-0 flex-1">
          <RailwayModelCard
            model={displayModel}
            editable={true}
            isWishlist={true}
            onModelUpdated={reload}
            beforeDetails={isWide.current ? undefined : panel}
          />
        </div>
      {/if}
      {#if isWide.current || !displayModel}
        <div class="w-full shrink-0 lg:w-80">{@render panel()}</div>
      {/if}
    </div>
  </div>

  <TrackPriceDrawer
    bind:open={trackPriceOpen}
    {wishlistId}
    {itemId}
    modelName={model?.description ?? itemId}
    sellers={sellers.items}
    currency={settingsState.settings.currency as Currency}
    onSellerCreated={handleSellerCreated}
    onSaved={() => void reload()}
  />

  {#if purchaseDialogOpen}
    <PurchaseDialog
      open={purchaseDialogOpen}
      {wishlistId}
      wishlistItemId={itemId}
      itemName={model?.description ?? itemId}
      initialNotes={wishlistItem.notes}
      initialPriceAmount={wishlistItem.desiredPrice
        ? Number(wishlistItem.desiredPrice.amount)
        : null}
      onClose={() => (purchaseDialogOpen = false)}
      onSuccess={handlePurchased}
    />
  {/if}
{/if}
