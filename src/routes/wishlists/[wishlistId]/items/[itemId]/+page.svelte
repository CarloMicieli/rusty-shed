<script lang="ts">
  import { page } from '$app/stores';
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { commands } from '$lib/bindings';
  import * as m from '$lib/paraglide/messages.js';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import { settingsState } from '$lib/features/settings/SettingsState.svelte';
  import type { Currency } from '$lib/bindings';
  import { toRailwayModel } from '$lib/features/collection/utils/modelViewMapper';
  import DetailBackLink from '$lib/components/DetailBackLink.svelte';
  import RailwayModelCard from '$lib/components/RailwayModelCard.svelte';
  import WishlistItemSidebar from '$lib/features/wishlists/components/WishlistItemSidebar.svelte';
  import TrackPriceDrawer from '$lib/features/wishlists/components/TrackPriceDrawer.svelte';
  import PurchaseDialog from '$lib/features/wishlists/components/PurchaseDialog.svelte';
  import { getWishlistContext } from '$lib/features/wishlists/WishlistState.svelte';
  import { toaster } from '$lib/toaster';
  import type {
    RailwayModelView,
    RailwayModelImageResponse,
    Seller,
    SellerView,
    WishlistItem,
    WishlistItemView
  } from '$lib/bindings';

  const wishlistId = $page.params.wishlistId as string;
  const itemId = $page.params.itemId as string;
  const wishlistState = getWishlistContext();

  let wishlistName = $state('');
  let wishlistItem = $state<WishlistItem | null>(null);
  let model = $state<RailwayModelView | null>(null);
  let imageResponse = $state<RailwayModelImageResponse | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let notFound = $state(false);
  let purchaseDialogOpen = $state(false);
  let trackPriceOpen = $state(false);
  let sellers = $state.raw<SellerView[]>([]);

  const backView = $derived.by(() => {
    const view = $page.url.searchParams.get('view');
    return view === 'table' || view === 'grid' ? view : null;
  });

  const backQuery = $derived.by(() => {
    return backView ? { view: backView } : undefined;
  });

  // Wide windows have room for the panel beside the model; on phones it goes
  // after the name and main facts, before the rolling stock
  const isWide = new MediaQuery('min-width: 1024px');

  const displayModel = $derived(model ? toRailwayModel(model, null, imageResponse) : null);

  async function loadData() {
    const wishlistView = await commands.getWishlistById(wishlistId);
    if (!wishlistView) {
      notFound = true;
      return;
    }

    wishlistName = wishlistView.name;
    const foundView = wishlistView.items?.find((i) => i.id === itemId) ?? null;

    if (!foundView) {
      notFound = true;
      return;
    }

    notFound = false;
    wishlistItem = normalizeItem(foundView);

    const [modelResult, imageResult] = await Promise.all([
      commands.getRailwayModelById(wishlistItem.railwayModelId, getLocale()),
      commands.getRailwayModelImage(wishlistItem.railwayModelId)
    ]);

    model = modelResult;
    imageResponse = imageResult;
  }

  async function handleModelUpdated() {
    try {
      await Promise.all([loadData(), wishlistState.loadWishlistItems(wishlistId)]);
    } catch (e) {
      error = e instanceof Error ? e.message : m.wishlist_item_error();
    }
  }

  async function handleSidebarUpdated() {
    try {
      await Promise.all([reloadItem(), wishlistState.loadWishlistItems(wishlistId)]);
    } catch (e) {
      error = e instanceof Error ? e.message : m.wishlist_item_error();
    }
  }

  function normalizeItem(v: WishlistItemView): WishlistItem {
    return {
      id: v.id,
      railwayModelId: v.railway_model_id,
      priority: v.priority,
      status: v.status,
      addedDate: v.added_date,
      removedDate: v.removed_date,
      notes: v.notes,
      desiredPrice: v.desired_price,
      purchasedPrice: v.purchased_price,
      trackedPrices: v.tracked_prices
    };
  }

  async function reloadItem() {
    await loadData();
  }

  function handlePurchaseSuccess() {
    purchaseDialogOpen = false;
    void Promise.all([reloadItem(), wishlistState.loadWishlistItems(wishlistId)]);
  }

  async function loadSellers() {
    try {
      sellers = await commands.getSellers();
    } catch (e) {
      console.error('[Wishlist] Failed to load the sellers:', e);
      toaster.error(m.wishlist_price_error_load_sellers());
    }
  }

  function handleSellerCreated(seller: Seller) {
    sellers = [...sellers, { ...seller, isSystemSeeded: false, usageCount: 0 }];
  }

  onMount(async () => {
    void loadSellers();
    try {
      await loadData();
    } catch (e) {
      error = e instanceof Error ? e.message : m.wishlist_item_error();
    } finally {
      loading = false;
    }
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
      onUpdate={handleSidebarUpdated}
      {sellers}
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
{:else if notFound}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{m.wishlist_item_not_found()}</p>
    <p class="text-sm text-muted-foreground">{m.wishlist_item_not_found_message()}</p>
    <DetailBackLink path="/wishlists" ariaLabel={m.wishlist_item_back()} query={backQuery} />
  </div>
{:else if error}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{error}</p>
    <DetailBackLink path="/wishlists" ariaLabel={m.wishlist_item_back()} query={backQuery} />
  </div>
{:else if wishlistItem}
  <div class="w-full max-w-full">
    <DetailBackLink
      path="/wishlists"
      ariaLabel={m.wishlist_item_back()}
      query={backQuery}
      class="mb-4"
    />

    <div class="flex items-start gap-4">
      {#if displayModel}
        <div class="min-w-0 flex-1">
          <RailwayModelCard
            model={displayModel}
            editable={true}
            isWishlist={true}
            showStatus={false}
            onModelUpdated={handleModelUpdated}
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
    {sellers}
    currency={settingsState.settings.currency as Currency}
    onSellerCreated={handleSellerCreated}
    onSaved={() => void handleSidebarUpdated()}
  />

  {#if purchaseDialogOpen}
    <PurchaseDialog
      open={purchaseDialogOpen}
      {wishlistId}
      wishlistItemId={itemId}
      itemName={model?.description ?? itemId}
      initialPriceAmount={wishlistItem.desiredPrice
        ? Number(wishlistItem.desiredPrice.amount)
        : null}
      onClose={() => (purchaseDialogOpen = false)}
      onSuccess={handlePurchaseSuccess}
    />
  {/if}
{/if}
