<script lang="ts">
  import { onMount } from 'svelte';
  import PackagePlus from '@lucide/svelte/icons/package-plus';
  import Plus from '@lucide/svelte/icons/plus';
  import TrainTrack from '@lucide/svelte/icons/train-track';
  import { Button, EmptyState, HeaderAction, Skeleton } from '#lib/components/index.ts';
  import FilterBar from '#lib/components/filters/FilterBar.svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import {
    AccessoriesHeader,
    CreateInventoryDialog,
    InventoryTabs,
    PurchasesByYear,
    RenameInventoryDialog
  } from '#lib/features/accessories/index.ts';
  import type {
    Manufacturer,
    TrackInventoryItemView,
    TrackProductView,
    TrackPurchaseView
  } from '#lib/bindings.ts';
  import AddTrackDrawer from '#lib/features/track-inventory/components/AddTrackDrawer.svelte';
  import AddTracksPurchaseDrawer from '#lib/features/track-inventory/components/AddTracksPurchaseDrawer.svelte';
  import QuantitiesDialog from '#lib/features/track-inventory/components/QuantitiesDialog.svelte';
  import TrackDetailsDrawer from '#lib/features/track-inventory/components/TrackDetailsDrawer.svelte';
  import TrackProductDrawer from '#lib/features/track-inventory/components/TrackProductDrawer.svelte';
  import TrackTable from '#lib/features/track-inventory/components/TrackTable.svelte';
  import {
    setTrackInventoryContext,
    TrackInventoryState
  } from '#lib/features/track-inventory/TrackInventoryState.svelte.ts';
  import { trackTitle } from '#lib/features/track-inventory/utils/track-items.ts';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';

  interface Confirmation {
    title: string;
    message: string;
    action: string;
    failure: string;
    run: () => Promise<SafeResult<unknown>>;
  }

  const tracks = new TrackInventoryState();
  setTrackInventoryContext(tracks);
  const drawers = getGlobalDrawers();

  const activeId = $derived(tracks.activeId);
  const inventories = $derived(tracks.inventories);
  const inventory = $derived(tracks.inventory);

  /** Nothing was saved yet: the first inventory is created with the first product */
  const isEmpty = $derived(inventories?.length === 0);

  let addOpen = $state(false);
  let createOpen = $state(false);
  let renameOpen = $state(false);
  let purchaseOpen = $state(false);
  let purchasedProductId = $state('');
  let editedPurchase = $state.raw<TrackPurchaseView | null>(null);
  let toEdit = $state.raw<TrackInventoryItemView | null>(null);
  let editedProduct = $state.raw<{
    product: TrackProductView;
    manufacturers: Manufacturer[];
  } | null>(null);
  let confirmation = $state.raw<Confirmation | null>(null);

  function toRow(purchase: TrackPurchaseView) {
    return {
      id: purchase.id,
      title: trackTitle(purchase.track_product),
      quantity: purchase.quantity,
      date: purchase.purchase_date,
      sellerId: purchase.seller_id,
      sellerName: purchase.seller_name,
      price: purchase.price
    };
  }

  /** Opens the drawer on a purchase, or to add one that may already have its product */
  function openPurchase(purchase: TrackPurchaseView | null = null, productId = '') {
    editedPurchase = purchase;
    purchasedProductId = productId;
    purchaseOpen = true;
  }

  /** Opens the form of the track whose details are shown, once it can offer the manufacturers */
  async function openProduct() {
    const product = tracks.shownProduct;
    if (!product) return;
    const result = await tracks.readManufacturers();
    // The details may show another track by now, or be closed
    if (tracks.shownTrackId !== product.track_id) return;
    if (result.ok) editedProduct = { product, manufacturers: result.data };
    else toaster.error({ title: m.scenery_error_load_form() });
  }

  async function saveQuantities(item: TrackInventoryItemView, quantity: number, required: number) {
    // The details are of a track of this inventory
    if (!activeId) throw new Error('No inventory is open');
    const result = await tracks.setQuantities(activeId, item, quantity, required);
    if (!result.ok) console.error('[Tracks] Failed to save the quantities:', result.error);
    return result;
  }

  function confirmDeletePurchase(purchase: TrackPurchaseView | null) {
    const id = activeId;
    if (!id || !purchase) return;
    confirmation = {
      title: m.track_purchase_delete_confirm_title(),
      message: m.track_purchase_delete_confirm_message({
        item: trackTitle(purchase.track_product),
        quantity: purchase.quantity
      }),
      action: m.track_purchase_delete(),
      failure: m.track_purchase_delete_failed(),
      run: () => tracks.deletePurchase(id, purchase.id)
    };
  }

  function confirmDelete() {
    const id = activeId;
    if (!id) return;
    confirmation = {
      title: m.track_inventory_delete_confirm_title(),
      message: m.track_inventory_delete_confirm_message(),
      action: m.track_inventory_delete_confirm(),
      failure: m.track_error_delete(),
      run: () => tracks.delete(id)
    };
  }

  function confirmRemove(item: TrackInventoryItemView) {
    const id = activeId;
    if (!id) return;
    confirmation = {
      title: m.track_inventory_delete_item_confirm_title(),
      message: m.track_inventory_delete_item_confirm_message({
        item: trackTitle(item.track_product)
      }),
      action: m.track_remove_item(),
      failure: m.track_inventory_delete_item_failed(),
      run: () => tracks.removeTrack(id, item.track_id)
    };
  }

  async function handleConfirm() {
    const confirmed = confirmation;
    confirmation = null;
    if (!confirmed) return;
    const result = await confirmed.run();
    if (!result.ok) {
      console.error('[Tracks] Failed to delete:', result.error);
      toaster.error({ title: confirmed.failure });
    }
  }

  onMount(() => {
    void tracks.load();
    return drawers.onSaved('purchase', () => void tracks.load());
  });
</script>

<svelte:head>
  <title>{m.track_inventories_title()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <AccessoriesHeader
    title={m.track_inventories_title()}
    description={m.track_inventories_subtitle()}
  >
    {#snippet actions()}
      {#if inventory || isEmpty}
        <div class="flex items-center gap-2">
          <HeaderAction
            label={m.accessories_add_product()}
            icon={PackagePlus}
            variant="outline"
            onclick={() => (addOpen = true)}
          />
          <HeaderAction
            label={m.track_inventory_detail_add_purchase()}
            icon={Plus}
            onclick={() => openPurchase()}
          />
        </div>
      {/if}
    {/snippet}
  </AccessoriesHeader>

  <div class="space-y-4 pt-4 md:pt-6">
    {#if inventories && inventories.length > 0}
      <InventoryTabs
        inventories={inventories.map(({ id, name, total_quantity }) => ({
          id,
          name,
          quantity: total_quantity
        }))}
        {activeId}
        onSelect={(id) => void tracks.select(id)}
        onCreate={() => (createOpen = true)}
        onRename={() => (renameOpen = true)}
        onDelete={confirmDelete}
      />
    {/if}

    {#if tracks.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.track_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(tracks.error)}</p>
        <Button variant="outline" onclick={() => void tracks.load()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if isEmpty}
      <EmptyState
        icon={TrainTrack}
        title={m.track_inventories_empty_title()}
        description={m.track_inventories_empty_message()}
        ctaLabel={m.track_inventory_detail_add_first_piece()}
        onCta={() => (addOpen = true)}
      />
    {:else if !inventory}
      <div class="space-y-3" role="status" aria-label={m.track_loading()}>
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else}
      {#if inventory.description}
        <p class="max-w-prose text-muted-foreground">{inventory.description}</p>
      {/if}

      {#if inventory.items.length === 0}
        <EmptyState
          icon={TrainTrack}
          title={m.track_inventory_detail_empty_items()}
          description={m.track_inventory_empty_hint()}
          ctaLabel={m.track_inventory_detail_add_first_piece()}
          onCta={() => (addOpen = true)}
        />
      {:else}
        <div class="space-y-3">
          <FilterBar
            bind:query={tracks.query}
            searchLabel={m.track_search()}
            groups={[]}
            categories={tracks.filter}
            hasActiveFilters={tracks.hasActiveFilters}
            resultCount={tracks.items.length}
            onClear={() => tracks.clearFilters()}
          />
        </div>
        {#if tracks.groups.length > 0}
          <TrackTable
            groups={tracks.groups}
            onShow={(item) => (tracks.shownTrackId = item.track_id)}
            onEdit={(item) => (toEdit = item)}
            onRemove={confirmRemove}
          />
        {:else}
          <div
            class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
          >
            <p class="text-lg font-semibold">{m.depot_no_results()}</p>
            <Button variant="outline" onclick={() => tracks.clearFilters()}>
              {m.collection_clear_filters()}
            </Button>
          </div>
        {/if}
      {/if}

      <div class="pt-6">
        <!-- Another inventory starts at its own latest year -->
        {#key activeId}
          <PurchasesByYear
            purchases={inventory.purchases.map(toRow)}
            onEdit={(id) => openPurchase(tracks.findPurchase(id))}
            onDelete={(id) => confirmDeletePurchase(tracks.findPurchase(id))}
          />
        {/key}
      </div>
    {/if}
  </div>
</div>

{#if addOpen}
  <AddTrackDrawer onClose={() => (addOpen = false)} />
{/if}
<CreateInventoryDialog
  bind:open={createOpen}
  title={m.track_inventory_create_dialog_title()}
  descriptionPlaceholder={m.create_inventory_desc_placeholder()}
  onCreate={(name, description) => tracks.create(name, description)}
/>
<RenameInventoryDialog
  bind:open={renameOpen}
  title={m.track_inventory_rename_dialog_title()}
  currentName={inventory?.name}
  onRename={async (newName) => {
    if (activeId) return tracks.rename(activeId, newName);
  }}
/>

<TrackDetailsDrawer
  product={tracks.shownProduct}
  item={tracks.shownItem}
  purchases={tracks.shownPurchases.map(toRow)}
  onClose={() => (tracks.shownTrackId = null)}
  onEditProduct={() => void openProduct()}
  onSaveQuantities={saveQuantities}
  onAddPurchase={() => openPurchase(null, tracks.shownTrackId ?? '')}
  onEditPurchase={(id) => openPurchase(tracks.findPurchase(id))}
  onDeletePurchase={(id) => confirmDeletePurchase(tracks.findPurchase(id))}
/>
<AddTracksPurchaseDrawer
  bind:open={purchaseOpen}
  inventoryId={activeId}
  purchase={editedPurchase}
  productId={purchasedProductId}
/>

{#if editedProduct}
  <TrackProductDrawer
    open
    manufacturers={editedProduct.manufacturers}
    edit={{ product: editedProduct.product, onUpdate: (args) => tracks.updateProduct(args) }}
    onClose={() => (editedProduct = null)}
    onSaved={() => (editedProduct = null)}
  />
{/if}

{#if toEdit && activeId}
  {const item = $derived(toEdit)}
  {const inventoryId = $derived(activeId)}
  <QuantitiesDialog
    {item}
    onSave={(quantity, required) => tracks.setQuantities(inventoryId, item, quantity, required)}
    onClose={() => (toEdit = null)}
  />
{/if}

{#if confirmation}
  <AlertDialog.Root open onOpenChange={(open) => !open && (confirmation = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{confirmation.title}</AlertDialog.Title>
        <AlertDialog.Description>{confirmation.message}</AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleConfirm()}>
          {confirmation.action}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
