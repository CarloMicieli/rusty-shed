<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import Trees from '@lucide/svelte/icons/trees';
  import type {
    SceneryInventoryItemView,
    SceneryInventoryListItem,
    SceneryInventoryView,
    SceneryPurchaseView
  } from '#lib/bindings.ts';
  import { Button, EmptyState, Input, Skeleton } from '#lib/components/index.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import {
    AccessoriesHeader,
    CreateInventoryDialog,
    InventoryTabs,
    PurchaseHistory,
    RenameInventoryDialog
  } from '#lib/features/accessories/index.ts';
  import { getSceneryInventoryContext } from '#lib/features/scenery-inventory/index.ts';
  import QuantityDialog from '#lib/features/scenery-inventory/components/QuantityDialog.svelte';
  import SceneryDetailsDrawer from '#lib/features/scenery-inventory/components/SceneryDetailsDrawer.svelte';
  import SceneryProductDrawer from '#lib/features/scenery-inventory/components/SceneryProductDrawer.svelte';
  import SceneryPurchaseDrawer from '#lib/features/scenery-inventory/components/SceneryPurchaseDrawer.svelte';
  import SceneryTable from '#lib/features/scenery-inventory/components/SceneryTable.svelte';
  import { sceneryTitle } from '#lib/features/scenery-inventory/utils/scenery-items.ts';
  import { recordedPurchases } from '#lib/features/purchases/recordedPurchases.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
  import { localeState } from '#lib/stores/locale.svelte.ts';
  import { toaster } from '#lib/toaster.ts';

  interface Confirmation {
    title: string;
    message: string;
    action: string;
    failure: string;
    run: () => Promise<void>;
  }

  const SEARCH_DELAY = 200;

  const service = getSceneryInventoryContext();

  let inventories = $state.raw<SceneryInventoryListItem[] | null>(null);
  let activeId = $state<string | null>(null);
  let inventory = $state.raw<SceneryInventoryView | null>(null);
  let error = $state<string | null>(null);

  let query = $state('');
  /** The ids of the products found; null while nothing is searched */
  let found = $state.raw<string[] | null>(null);
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  let lastSearch = 0;

  let createOpen = $state(false);
  let renameOpen = $state(false);
  let purchaseOpen = $state(false);
  let editedPurchase = $state.raw<SceneryPurchaseView | null>(null);
  let purchasedProductId = $state('');
  let productOpen = $state(false);
  let editedProductId = $state<string | null>(null);
  let shownProductId = $state<string | null>(null);
  let toCount = $state.raw<SceneryInventoryItemView | null>(null);
  let confirmation = $state.raw<Confirmation | null>(null);

  const items = $derived(
    (inventory?.items ?? []).filter((item) => found?.includes(item.product.id) ?? true)
  );
  const shownItem = $derived(inventory?.items.find((item) => item.product.id === shownProductId));
  const shownPurchases = $derived(
    (inventory?.purchases ?? []).filter((purchase) => purchase.product.id === shownProductId)
  );
  /** Still known from its purchases when none are left in stock */
  const shownProduct = $derived(shownItem?.product ?? shownPurchases[0]?.product ?? null);

  function toRow(purchase: SceneryPurchaseView) {
    return {
      id: purchase.id,
      title: sceneryTitle(purchase.product),
      quantity: purchase.quantity,
      date: purchase.purchaseDate,
      sellerName: purchase.sellerName,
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
      console.error('[Scenery] Failed to load:', err);
      error = getErrorMessage(normalizeError(err));
    }
  }

  async function select(id: string | null) {
    if (id !== activeId) {
      inventory = null;
      shownProductId = null;
      query = '';
    }
    activeId = id;
    error = null;
    // The texts may have changed as well
    search(0);
    if (id === null) return;
    try {
      const view = await service.fetchInventory(id, localeState.activeLocale);
      // Another one may have been selected in the meantime
      if (activeId === id) inventory = view;
    } catch (err) {
      console.error('[Scenery] Failed to load the inventory:', err);
      if (activeId === id) error = getErrorMessage(normalizeError(err));
    }
  }

  /** Searches once typing stops; only the answer to the last search counts */
  function search(delay = SEARCH_DELAY) {
    clearTimeout(searchTimer);
    const id = ++lastSearch;
    const text = query.trim();
    if (!text) {
      found = null;
      return;
    }
    searchTimer = setTimeout(async () => {
      try {
        const ids = await service.searchProducts(text, localeState.activeLocale);
        if (id === lastSearch) found = ids;
      } catch (err) {
        console.error('[Scenery] Failed to search:', err);
        if (id === lastSearch) toaster.error({ title: m.scenery_search_failed() });
      }
    }, delay);
  }

  function clearSearch() {
    query = '';
    search();
  }

  async function handleCreate(name: string, description: string) {
    await load(await service.createInventory({ name, description: description || null }));
  }

  async function handleRename(newName: string) {
    if (!activeId) return;
    await service.renameInventory(activeId, newName);
    await load();
  }

  async function handleSaveQuantity(item: SceneryInventoryItemView, quantity: number) {
    if (!activeId || quantity === item.quantity) return;
    await service.setQuantity(activeId, item.product.id, quantity);
    await load();
  }

  function editProduct(id: string) {
    editedProductId = id;
    productOpen = true;
  }

  function addPurchase(productId = '') {
    editedPurchase = null;
    purchasedProductId = productId;
    purchaseOpen = true;
  }

  function findPurchase(id: string): SceneryPurchaseView | null {
    return inventory?.purchases.find((purchase) => purchase.id === id) ?? null;
  }

  function editPurchase(id: string) {
    editedPurchase = findPurchase(id);
    if (editedPurchase) purchaseOpen = true;
  }

  function confirmDeletePurchase(purchaseId: string) {
    const id = activeId;
    const purchase = findPurchase(purchaseId);
    if (!id || !purchase) return;
    confirmation = {
      title: m.track_purchase_delete_confirm_title(),
      message: m.track_purchase_delete_confirm_message({
        item: sceneryTitle(purchase.product),
        quantity: purchase.quantity
      }),
      action: m.track_purchase_delete(),
      failure: m.track_purchase_delete_failed(),
      run: () => service.deletePurchase(id, purchaseId)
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

  function confirmRemove({ product }: SceneryInventoryItemView) {
    const id = activeId;
    if (!id) return;
    confirmation = {
      title: m.scenery_remove_confirm_title(),
      message: m.scenery_remove_confirm_message({ item: sceneryTitle(product) }),
      action: m.track_remove_item(),
      failure: m.scenery_remove_failed(),
      run: () => service.setQuantity(id, product.id, 0)
    };
  }

  async function handleConfirm() {
    const confirmed = confirmation;
    confirmation = null;
    if (!confirmed) return;
    try {
      await confirmed.run();
    } catch (err) {
      console.error('[Scenery] Failed to delete:', err);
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
  onDestroy(() => clearTimeout(searchTimer));
</script>

<svelte:head>
  <title>{m.app_scenery()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <AccessoriesHeader title={m.app_scenery()} description={m.scenery_subtitle()}>
    {#snippet actions()}
      {#if inventory}
        <Button variant="rusty" class="h-11 md:h-9" onclick={() => addPurchase()}>
          <Plus size={18} aria-hidden="true" />
          {m.track_inventory_detail_add_purchase()}
        </Button>
      {/if}
    {/snippet}
  </AccessoriesHeader>

  <div class="space-y-4 pt-4 md:pt-6">
    {#if inventories && inventories.length > 0}
      <InventoryTabs
        inventories={inventories.map(({ id, name, totalQuantity }) => ({
          id,
          name,
          quantity: totalQuantity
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
        <p class="font-semibold text-destructive">{m.scenery_error_load()}</p>
        <p class="text-sm text-muted-foreground">{error}</p>
        <Button variant="outline" onclick={() => void load()}>{m.maintenance_error_retry()}</Button>
      </div>
    {:else if inventories?.length === 0}
      <EmptyState
        icon={Trees}
        title={m.scenery_empty_title()}
        description={m.scenery_empty_message()}
        ctaLabel={m.track_inventories_create_button()}
        onCta={() => (createOpen = true)}
      />
    {:else if !inventory}
      <div class="space-y-3" role="status" aria-label={m.scenery_loading()}>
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
          icon={Trees}
          title={m.track_inventory_detail_empty_items()}
          description={m.scenery_empty_hint()}
          ctaLabel={m.scenery_add_first_product()}
          onCta={() => addPurchase()}
        />
      {:else}
        <Input
          type="search"
          class="h-11 w-full md:h-9 md:max-w-xl"
          aria-label={m.scenery_search()}
          placeholder={m.scenery_search()}
          bind:value={query}
          oninput={() => search()}
        />
        {#if items.length > 0}
          <SceneryTable
            {items}
            onShow={(item) => (shownProductId = item.product.id)}
            onEditProduct={(item) => editProduct(item.product.id)}
            onEditQuantity={(item) => (toCount = item)}
            onRemove={confirmRemove}
          />
        {:else}
          <div
            class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
          >
            <p class="text-lg font-semibold">{m.depot_no_results()}</p>
            <Button variant="outline" onclick={clearSearch}>{m.collection_clear_filters()}</Button>
          </div>
        {/if}
      {/if}

      <div class="pt-6">
        <PurchaseHistory
          purchases={inventory.purchases.map(toRow)}
          onEdit={editPurchase}
          onDelete={confirmDeletePurchase}
        />
      </div>
    {/if}
  </div>
</div>

<CreateInventoryDialog
  bind:open={createOpen}
  title={m.scenery_create_dialog_title()}
  descriptionPlaceholder={m.scenery_inventory_description_placeholder()}
  onCreate={handleCreate}
/>
<RenameInventoryDialog
  bind:open={renameOpen}
  title={m.scenery_rename_dialog_title()}
  currentName={inventory?.name}
  onRename={handleRename}
/>

<SceneryDetailsDrawer
  product={shownProduct}
  quantity={shownItem?.quantity ?? 0}
  purchases={shownPurchases.map(toRow)}
  onClose={() => (shownProductId = null)}
  onEditProduct={() => shownProductId && editProduct(shownProductId)}
  onAddPurchase={() => addPurchase(shownProductId ?? '')}
  onEditPurchase={editPurchase}
  onDeletePurchase={confirmDeletePurchase}
/>
<SceneryProductDrawer
  bind:open={productOpen}
  productId={editedProductId}
  onSaved={() => void load()}
/>
<SceneryPurchaseDrawer
  bind:open={purchaseOpen}
  inventoryId={activeId ?? ''}
  purchase={editedPurchase}
  productId={purchasedProductId}
  onSaved={() => void load()}
  onProductSaved={() => void load()}
/>

{#if toCount}
  {const item = $derived(toCount)}
  <QuantityDialog
    {item}
    onSave={(quantity) => handleSaveQuantity(item, quantity)}
    onClose={() => (toCount = null)}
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
