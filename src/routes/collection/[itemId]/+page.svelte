<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { goBack } from '#lib/go-back.ts';
  import Wrench from '@lucide/svelte/icons/wrench';
  import { getCollectionContext } from '#lib/features/collecting/CollectionState.svelte.ts';
  import { CollectionItemState } from '#lib/features/collecting/CollectionItemState.svelte.ts';
  import { showDeleteResult } from '#lib/features/collecting/utils/delete-message.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toRailwayModel } from '#lib/features/collecting/utils/modelViewMapper.ts';
  import { RailwayModelCard } from '#lib/features/catalog/index.ts';
  import DetailBackLink from '#lib/components/DetailBackLink.svelte';
  import CollectionItemSidebar from '#lib/features/collecting/components/CollectionItemSidebar.svelte';
  import DeleteModelButton from '#lib/features/collecting/components/DeleteModelButton.svelte';
  import SetVehicles from '#lib/features/collecting/components/SetVehicles.svelte';
  import ServiceHistory from '#lib/features/collecting/components/ServiceHistory.svelte';
  import ServiceDueNotice from '#lib/features/collecting/components/ServiceDueNotice.svelte';
  import { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';
  import { isOwnedItem } from '#lib/utils/collection-item.ts';
  import { getDashboardContext } from '#lib/features/dashboard/index.ts';
  import { modelTitle } from '#lib/utils/rolling-stock-summary.ts';
  import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
  import * as Popover from '#lib/components/ui/popover/index.ts';

  const collectionState = getCollectionContext();

  const itemId = `trn:collection-item:${page.params.itemId}`;

  const itemState = new CollectionItemState(itemId, collectionState);
  const collectionItem = $derived(itemState.item);
  const displayModel = $derived(
    itemState.model ? toRailwayModel(itemState.model, collectionItem, itemState.imagePath) : null
  );

  const dashboard = getDashboardContext();
  const drawers = getGlobalDrawers();
  const formationUsage = new FormationUsageState();

  /** Vehicles on the shelf: a preorder hasn't arrived and a sold one is someone else's to service */
  const serviceableIds = $derived(
    collectionItem && isOwnedItem(collectionItem)
      ? collectionItem.rollingStocks.map((vehicle) => vehicle.id)
      : []
  );
  const serviceableVehicles = $derived(
    collectionItem?.rollingStocks.filter((vehicle) => serviceableIds.includes(vehicle.id)) ?? []
  );
  let vehiclePickerOpen = $state(false);

  function logServiceFor(ownedRollingStockId: string) {
    vehiclePickerOpen = false;
    drawers.logMaintenance(ownedRollingStockId);
  }

  const dueCards = $derived(
    dashboard.dueMaintenance.filter((card) => serviceableIds.includes(card.ownedRollingStockId))
  );

  /** A sold model keeps its past services, but an empty history would be of no use there */
  const showServiceHistory = $derived(serviceableIds.length > 0 || itemState.services.length > 0);

  let isDeleting = $state(false);

  async function handleDelete() {
    isDeleting = true;
    const result = await collectionState.deleteItem(itemId);
    isDeleting = false;
    showDeleteResult(result);
    // Only going forward again leads to the model that is gone, and its page says so
    if (result.ok) await goBack(resolve('collection'));
  }

  onMount(() => {
    void dashboard.loadDueMaintenance();
    void itemState.load();
    void itemState.loadServices();
    void formationUsage.load();
    return drawers.onSaved('service', () => void itemState.loadServices());
  });
</script>

<svelte:head>
  <title>
    {collectionItem
      ? `${modelTitle({ ...collectionItem.railwayModel, product_code: collectionItem.railwayModel.productCode })} — ${m.app_collection()}`
      : m.app_collection()}
  </title>
</svelte:head>

{#if itemState.isLoading}
  <div class="flex h-64 items-center justify-center">
    <div class="flex flex-col items-center gap-3">
      <div
        class="h-8 w-8 animate-spin rounded-full border-2 border-primary border-t-transparent"
      ></div>
      <p class="text-sm text-muted-foreground">{m.collection_item_loading()}</p>
    </div>
  </div>
{:else if itemState.isMissing}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{m.collection_item_not_found()}</p>
    <p class="text-sm text-muted-foreground">{m.collection_item_not_found_message()}</p>
    <DetailBackLink path="/collection" ariaLabel={m.collection_item_back()} toOrigin />
  </div>
{:else if itemState.error}
  <div class="flex h-64 flex-col items-center justify-center gap-4 text-center">
    <p class="text-lg font-semibold text-destructive">{m.collection_item_error()}</p>
    <p class="text-sm text-muted-foreground">{getErrorMessage(itemState.error)}</p>
    <DetailBackLink path="/collection" ariaLabel={m.collection_item_back()} toOrigin />
  </div>
{:else if collectionItem}
  <div class="w-full max-w-full">
    <div class="mb-4 flex items-center justify-between gap-4">
      <DetailBackLink path="/collection" ariaLabel={m.collection_item_back()} toOrigin />
      <div class="flex flex-wrap items-center justify-end gap-2">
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
        <!-- A sold model stays in the collection as a record of the sale -->
        {#if collectionItem.removedDate == null}
          <DeleteModelButton item={collectionItem} disabled={isDeleting} onDelete={handleDelete} />
        {/if}
      </div>
    </div>

    {#if dueCards.length > 0}
      <div class="mb-4 space-y-2">
        {#each dueCards as card (card.id)}
          <ServiceDueNotice item={collectionItem} {card} onLogService={drawers.logMaintenance} />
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
            onModelUpdated={() => itemState.load({ refresh: true })}
          />
        {/if}
      </div>

      <!-- Right panel: Sidebar -->
      <div class="w-full shrink-0 space-y-4 lg:w-80">
        <CollectionItemSidebar
          item={collectionItem}
          seller={itemState.seller}
          onItemUpdated={() => itemState.load()}
        />

        {#if collectionItem.rollingStocks.length > 1}
          <SetVehicles item={collectionItem} usage={formationUsage} />
        {/if}

        {#if showServiceHistory}
          <ServiceHistory
            item={collectionItem}
            cards={itemState.services}
            failed={itemState.servicesFailed}
          />
        {/if}
      </div>
    </div>
  </div>
{/if}
