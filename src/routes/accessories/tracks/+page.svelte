<script lang="ts">
  import { untrack } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import TrainTrack from '@lucide/svelte/icons/train-track';
  import { Button, EmptyState, Input, Skeleton } from '#lib/components/index.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import {
    AccessoriesHeader,
    CreateInventoryDialog,
    InventoryTabs,
    PurchaseHistory,
    RenameInventoryDialog
  } from '#lib/features/accessories/index.ts';
  import { getTrackInventoryContext } from '#lib/features/track-inventory/index.ts';
  import type {
    TrackInventoryItemView,
    TrackInventoryListItem,
    TrackInventoryView
  } from '#lib/features/track-inventory/index.ts';
  import type { TrackPurchaseView } from '#lib/bindings.ts';
  import AddTracksPurchaseDrawer from '#lib/features/track-inventory/components/AddTracksPurchaseDrawer.svelte';
  import QuantitiesDialog from '#lib/features/track-inventory/components/QuantitiesDialog.svelte';
  import TrackDetailsDrawer from '#lib/features/track-inventory/components/TrackDetailsDrawer.svelte';
  import TrackTable from '#lib/features/track-inventory/components/TrackTable.svelte';
  import {
    groupItems,
    matchesQuery,
    trackTitle
  } from '#lib/features/track-inventory/utils/track-items.ts';
  import { normalizeError } from '#lib/shared/services/TauriAdapter.ts';
  import { recordedPurchases } from '#lib/features/purchases/recordedPurchases.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { localeState } from '#lib/stores/locale.svelte.ts';
  import { toaster } from '#lib/toaster.ts';

  interface Confirmation {
    title: string;
    message: string;
    action: string;
    failure: string;
    run: () => Promise<void>;
  }

  const service = getTrackInventoryContext();

  let inventories = $state.raw<TrackInventoryListItem[] | null>(null);
  let activeId = $state<string | null>(null);
  let inventory = $state.raw<TrackInventoryView | null>(null);
  let error = $state<string | null>(null);
  let query = $state('');

  let createOpen = $state(false);
  let renameOpen = $state(false);
  let purchaseOpen = $state(false);
  let editedPurchase = $state.raw<TrackPurchaseView | null>(null);
  let shownTrackId = $state<string | null>(null);
  let toEdit = $state.raw<TrackInventoryItemView | null>(null);
  let confirmation = $state.raw<Confirmation | null>(null);

  const groups = $derived(
    groupItems((inventory?.items ?? []).filter((item) => matchesQuery(item, query)))
  );

  const shownItem = $derived(inventory?.items.find((item) => item.track_id === shownTrackId));
  const shownPurchases = $derived(
    (inventory?.purchases ?? []).filter(
      (purchase) => purchase.track_product.track_id === shownTrackId
    )
  );
  /** Still known from its purchases when none are left in stock */
  const shownProduct = $derived(
    shownItem?.track_product ?? shownPurchases[0]?.track_product ?? null
  );

  function toRow(purchase: TrackPurchaseView) {
    return {
      id: purchase.id,
      title: trackTitle(purchase.track_product),
      quantity: purchase.quantity,
      date: purchase.purchase_date,
      sellerName: purchase.seller_name,
      price: purchase.price
    };
  }

  /** Reads the list and the inventory on screen, or the first one when that is gone */
  async function load(id: string | null = activeId) {
    error = null;
    try {
      const list = await service.fetchInventories();
      const next = list.some((other) => other.id === id) ? id : (list[0]?.id ?? null);
      inventories = list;
      await select(next);
    } catch (err) {
      console.error('[Tracks] Failed to load:', err);
      error = normalizeError(err).message;
    }
  }

  async function select(id: string | null) {
    if (id !== activeId) {
      inventory = null;
      shownTrackId = null;
      query = '';
    }
    activeId = id;
    error = null;
    if (id === null) return;
    try {
      const view = await service.fetchInventory(id, localeState.activeLocale);
      // Another one may have been selected in the meantime
      if (activeId === id) inventory = view;
    } catch (err) {
      console.error('[Tracks] Failed to load the inventory:', err);
      if (activeId === id) error = normalizeError(err).message;
    }
  }

  async function handleCreate(name: string, description: string) {
    await load(await service.createInventory({ name, description }));
  }

  async function handleRename(newName: string) {
    if (!activeId) return;
    await service.renameInventory({ id: activeId, newName });
    await load();
  }

  async function handleSaveQuantities(
    item: TrackInventoryItemView,
    quantity: number,
    required: number
  ) {
    if (!activeId) return;
    if (quantity !== item.quantity) {
      await service.setItemQuantity({ inventoryId: activeId, trackId: item.track_id, quantity });
    }
    if (required !== item.required) {
      await service.setItemRequired(activeId, item.track_id, required);
    }
    await load();
  }

  /** Opens the drawer on a purchase, or empty to add one */
  function openPurchase(purchase: TrackPurchaseView | null = null) {
    editedPurchase = purchase;
    purchaseOpen = true;
  }

  function findPurchase(id: string): TrackPurchaseView | null {
    return inventory?.purchases.find((purchase) => purchase.id === id) ?? null;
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
      run: () => service.deletePurchase({ inventoryId: id, purchaseId: purchase.id })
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
      run: () => service.deleteInventory(id)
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
      run: () => service.removeItem(id, item.track_id)
    };
  }

  async function handleConfirm() {
    const confirmed = confirmation;
    confirmation = null;
    if (!confirmed) return;
    try {
      await confirmed.run();
    } catch (err) {
      console.error('[Tracks] Failed to delete:', err);
      toaster.error({ title: confirmed.failure });
      return;
    }
    await load();
  }

  // Loads again what was bought from the menu while this page is open
  $effect(() => {
    void recordedPurchases.count;
    untrack(() => void load());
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
      {#if inventory}
        <Button variant="rusty" class="h-11 md:h-9" onclick={() => openPurchase()}>
          <Plus size={18} aria-hidden="true" />
          {m.track_inventory_detail_add_purchase()}
        </Button>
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
        onSelect={(id) => void select(id)}
        onCreate={() => (createOpen = true)}
        onRename={() => (renameOpen = true)}
        onDelete={confirmDelete}
      />
    {/if}

    {#if error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.track_error_load()}</p>
        <p class="text-sm text-muted-foreground">{error}</p>
        <Button variant="outline" onclick={() => void load()}>{m.maintenance_error_retry()}</Button>
      </div>
    {:else if inventories?.length === 0}
      <EmptyState
        icon={TrainTrack}
        title={m.track_inventories_empty_title()}
        description={m.track_inventories_empty_message()}
        ctaLabel={m.track_inventories_create_button()}
        onCta={() => (createOpen = true)}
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
          onCta={() => openPurchase()}
        />
      {:else}
        <Input
          type="search"
          class="h-11 w-full md:h-9 md:max-w-xl"
          aria-label={m.track_search()}
          placeholder={m.track_search()}
          bind:value={query}
        />
        {#if groups.length > 0}
          <TrackTable
            {groups}
            onShow={(item) => (shownTrackId = item.track_id)}
            onEdit={(item) => (toEdit = item)}
            onRemove={confirmRemove}
          />
        {:else}
          <div
            class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
          >
            <p class="text-lg font-semibold">{m.depot_no_results()}</p>
            <Button variant="outline" onclick={() => (query = '')}>
              {m.collection_clear_filters()}
            </Button>
          </div>
        {/if}
      {/if}

      <div class="pt-6">
        <PurchaseHistory
          purchases={inventory.purchases.map(toRow)}
          onEdit={(id) => openPurchase(findPurchase(id))}
          onDelete={(id) => confirmDeletePurchase(findPurchase(id))}
        />
      </div>
    {/if}
  </div>
</div>

<CreateInventoryDialog
  bind:open={createOpen}
  title={m.track_inventory_create_dialog_title()}
  descriptionPlaceholder={m.create_inventory_desc_placeholder()}
  onCreate={handleCreate}
/>
<RenameInventoryDialog
  bind:open={renameOpen}
  title={m.track_inventory_rename_dialog_title()}
  currentName={inventory?.name}
  onRename={handleRename}
/>

<TrackDetailsDrawer
  product={shownProduct}
  item={shownItem}
  purchases={shownPurchases.map(toRow)}
  onClose={() => (shownTrackId = null)}
  onEditQuantities={() => (toEdit = shownItem ?? null)}
  onEditPurchase={(id) => openPurchase(findPurchase(id))}
  onDeletePurchase={(id) => confirmDeletePurchase(findPurchase(id))}
/>
<AddTracksPurchaseDrawer
  bind:open={purchaseOpen}
  inventoryId={activeId ?? ''}
  purchase={editedPurchase}
  onPurchaseSaved={() => void load()}
/>

{#if toEdit}
  {const item = $derived(toEdit)}
  <QuantitiesDialog
    {item}
    onSave={(quantity, required) => handleSaveQuantities(item, quantity, required)}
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
