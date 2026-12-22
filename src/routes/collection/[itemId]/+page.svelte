<script lang="ts">
  import { page } from '$app/stores';
  import { getContext, onMount, untrack } from 'svelte';
  import Wrench from '@lucide/svelte/icons/wrench';
  import { collectionState } from '$lib/features/collection/CollectionState.svelte';
  import { commands } from '$lib/bindings';
  import * as m from '$lib/paraglide/messages.js';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import { toRailwayModel } from '$lib/features/collection/utils/modelViewMapper';
  import RailwayModelCard from '$lib/components/RailwayModelCard.svelte';
  import DetailBackLink from '$lib/components/DetailBackLink.svelte';
  import CollectionItemSidebar from '$lib/features/collection/components/CollectionItemSidebar.svelte';
  import ServiceHistory from '$lib/features/collection/components/ServiceHistory.svelte';
  import ServiceDueNotice from '$lib/features/collection/components/ServiceDueNotice.svelte';
  import { isSoldItem } from '$lib/features/collection/utils/cardDataMapper';
  import { getDashboardContext } from '$lib/features/dashboard/DashboardState.svelte';
  import { modelTitle } from '$lib/components/model-details/components/rolling-stock-summary';
  import { Button, buttonVariants } from '$lib/components/ui/button';
  import * as Popover from '$lib/components/ui/popover';
  import type {
    RailwayModelView,
    RailwayModelImageResponse,
    SellerView,
    CollectionItemView,
    MaintenanceCardView
  } from '$lib/bindings';

  const itemId = `trn:collection-item:${$page.params.itemId}`;

  let collectionItem = $state<CollectionItemView | null>(null);
  let model = $state<RailwayModelView | null>(null);
  let imageResponse = $state<RailwayModelImageResponse | null>(null);
  let seller = $state<SellerView | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let notFound = $state(false);

  const displayModel = $derived(
    model ? toRailwayModel(model, collectionItem, imageResponse) : null
  );

  const dashboard = getDashboardContext();
  const openLogMaintenanceDrawer = getContext<(ownedRollingStockId?: string) => void>(
    'openLogMaintenanceDrawer'
  );

  /** Vehicles on the shelf: a preorder hasn't arrived and a sold one is someone else's to service */
  const serviceableIds = $derived(
    collectionItem &&
      collectionItem.purchaseInfo?.kind !== 'preOrdered' &&
      !isSoldItem(collectionItem.purchaseInfo, collectionItem.removedDate)
      ? collectionItem.rollingStocks.map((vehicle) => vehicle.id)
      : []
  );
  const serviceableVehicles = $derived(
    collectionItem?.rollingStocks.filter((vehicle) => serviceableIds.includes(vehicle.id)) ?? []
  );
  let vehiclePickerOpen = $state(false);

  function logServiceFor(ownedRollingStockId: string) {
    vehiclePickerOpen = false;
    openLogMaintenanceDrawer(ownedRollingStockId);
  }

  const dueCards = $derived(
    dashboard.dueMaintenance.filter((card) => serviceableIds.includes(card.ownedRollingStockId))
  );

  let serviceCards = $state.raw<MaintenanceCardView[]>([]);
  let serviceHistoryFailed = $state(false);
  let serviceHistoryRequest = 0;

  /** A sold model keeps its past services, but an empty history would be of no use there */
  const showServiceHistory = $derived(serviceableIds.length > 0 || serviceCards.length > 0);

  async function loadServiceHistory() {
    const request = ++serviceHistoryRequest;
    try {
      const cards = await commands.getCollectionItemMaintenance(itemId);
      if (request !== serviceHistoryRequest) return;
      serviceCards = cards;
      serviceHistoryFailed = false;
    } catch {
      if (request === serviceHistoryRequest) serviceHistoryFailed = true;
    }
  }

  // The layout reloads the due list after a service is logged, from here or from the Add menu,
  // so a new list is the signal that the history may have changed too
  $effect(() => {
    void dashboard.dueMaintenance;
    untrack(() => void loadServiceHistory());
  });

  async function loadData(options: { forceCollectionRefresh?: boolean } = {}) {
    const { forceCollectionRefresh = false } = options;

    if (forceCollectionRefresh) {
      await collectionState.forceRefresh();
    } else {
      await collectionState.fetchCollection();
    }

    const found = collectionState.getItemById(itemId);
    if (!found) {
      notFound = true;
      return;
    }

    notFound = false;
    collectionItem = found;

    const railwayModelId = collectionItem.railwayModel.railwayModelId;
    const sellerId = (() => {
      const info = collectionItem.purchaseInfo;
      if (!info) return null;
      switch (info.kind) {
        case 'purchased':
          return info.data.seller;
        case 'preOrdered':
          return info.data.seller;
        case 'sold':
          return info.data.seller;
        default:
          return null;
      }
    })();

    const result = await commands.getCollectionItemDetails(
      railwayModelId,
      sellerId ?? null,
      getLocale()
    );

    model = result.model;
    imageResponse = result.image;
    seller = result.seller;
  }

  async function handleModelUpdated() {
    try {
      await loadData({ forceCollectionRefresh: true });
    } catch (e) {
      error = e instanceof Error ? e.message : m.collection_item_error();
    }
  }

  onMount(async () => {
    void dashboard.loadDueMaintenance();
    try {
      await loadData();
    } catch (e) {
      error = e instanceof Error ? e.message : m.collection_item_error();
    } finally {
      loading = false;
    }
  });
</script>

<svelte:head>
  <title>
    {collectionItem
      ? `${modelTitle({ ...collectionItem.railwayModel, product_code: collectionItem.railwayModel.productCode })} — ${m.app_collection()}`
      : m.app_collection()}
  </title>
</svelte:head>

{#if loading}
  <div class="flex h-64 items-center justify-center">
    <div class="flex flex-col items-center gap-3">
      <div
        class="h-8 w-8 animate-spin rounded-full border-2 border-primary border-t-transparent"
      ></div>
      <p class="text-sm text-muted-foreground">{m.collection_item_loading()}</p>
    </div>
  </div>
{:else if notFound}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{m.collection_item_not_found()}</p>
    <p class="text-sm text-muted-foreground">{m.collection_item_not_found_message()}</p>
    <DetailBackLink path="/collection" ariaLabel={m.collection_item_back()} />
  </div>
{:else if error}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{error}</p>
    <DetailBackLink path="/collection" ariaLabel={m.collection_item_back()} />
  </div>
{:else if collectionItem}
  <div class="w-full max-w-full">
    <div class="mb-4 flex items-center justify-between gap-4">
      <DetailBackLink path="/collection" ariaLabel={m.collection_item_back()} />
      {#if serviceableIds.length > 0 && dueCards.length === 0}
        {#if serviceableVehicles.length === 1}
          <Button variant="outline" onclick={() => logServiceFor(serviceableIds[0])}>
            <Wrench aria-hidden="true" />
            {m.collection_panel_log_service()}
          </Button>
        {:else}
          <!-- Services are logged per vehicle, so a set asks which one first -->
          <Popover.Root bind:open={vehiclePickerOpen}>
            <Popover.Trigger class={buttonVariants({ variant: 'outline' })}>
              <Wrench aria-hidden="true" />
              {m.collection_panel_log_service()}
            </Popover.Trigger>
            <Popover.Content align="end" class="w-64 p-1">
              {#each serviceableVehicles as vehicle (vehicle.id)}
                <Button
                  variant="ghost"
                  class="w-full justify-start"
                  onclick={() => logServiceFor(vehicle.id)}
                >
                  <span class="truncate">
                    {[vehicle.railwayCompanyName, vehicle.series, vehicle.roadNumber]
                      .filter(Boolean)
                      .join(' ')}
                  </span>
                </Button>
              {/each}
            </Popover.Content>
          </Popover.Root>
        {/if}
      {/if}
    </div>

    {#if dueCards.length > 0}
      <div class="mb-4 space-y-2">
        {#each dueCards as card (card.id)}
          <ServiceDueNotice item={collectionItem} {card} onLogService={openLogMaintenanceDrawer} />
        {/each}
      </div>
    {/if}

    <div class="flex flex-col gap-4 lg:flex-row lg:items-start">
      <!-- Left panel: Railway model card -->
      <div class="min-w-0 flex-1">
        {#if displayModel}
          <RailwayModelCard
            model={displayModel}
            editable={true}
            showStatus={false}
            onModelUpdated={handleModelUpdated}
          />
        {/if}
      </div>

      <!-- Right panel: Sidebar -->
      <div class="w-full shrink-0 space-y-4 lg:w-80">
        <CollectionItemSidebar item={collectionItem} {seller} onItemUpdated={handleModelUpdated} />
        {#if showServiceHistory}
          <ServiceHistory
            item={collectionItem}
            cards={serviceCards}
            failed={serviceHistoryFailed}
          />
        {/if}
      </div>
    </div>
  </div>
{/if}
