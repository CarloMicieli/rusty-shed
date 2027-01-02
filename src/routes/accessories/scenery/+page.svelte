<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import PackagePlus from '@lucide/svelte/icons/package-plus';
  import Plus from '@lucide/svelte/icons/plus';
  import Trees from '@lucide/svelte/icons/trees';
  import type { SceneryInventoryItemView, SceneryPurchaseView } from '#lib/bindings.ts';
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
  import AddSceneryDrawer from '#lib/features/scenery-inventory/components/AddSceneryDrawer.svelte';
  import QuantityDialog from '#lib/features/scenery-inventory/components/QuantityDialog.svelte';
  import SceneryDetailsDrawer from '#lib/features/scenery-inventory/components/SceneryDetailsDrawer.svelte';
  import SceneryProductDrawer from '#lib/features/scenery-inventory/components/SceneryProductDrawer.svelte';
  import SceneryPurchaseDrawer from '#lib/features/scenery-inventory/components/SceneryPurchaseDrawer.svelte';
  import SceneryTable from '#lib/features/scenery-inventory/components/SceneryTable.svelte';
  import {
    SceneryInventoryState,
    setSceneryInventoryContext
  } from '#lib/features/scenery-inventory/SceneryInventoryState.svelte.ts';
  import { sceneryTitle } from '#lib/features/scenery-inventory/utils/scenery-items.ts';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';

  interface Confirmation {
    title: string;
    message: string;
    action: string;
    failure: string;
    run: () => Promise<SafeResult<unknown>>;
  }

  const scenery = new SceneryInventoryState();
  setSceneryInventoryContext(scenery);
  const drawers = getGlobalDrawers();

  const activeId = $derived(scenery.activeId);
  const inventories = $derived(scenery.inventories);
  const inventory = $derived(scenery.inventory);

  /** Nothing was saved yet: the first inventory is created with the first product */
  const isEmpty = $derived(inventories?.length === 0);

  let addOpen = $state(false);
  let createOpen = $state(false);
  let renameOpen = $state(false);
  let purchaseOpen = $state(false);
  let editedPurchase = $state.raw<SceneryPurchaseView | null>(null);
  let purchasedProductId = $state('');
  let productOpen = $state(false);
  let editedProductId = $state<string | null>(null);
  let toCount = $state.raw<SceneryInventoryItemView | null>(null);
  let confirmation = $state.raw<Confirmation | null>(null);

  function toRow(purchase: SceneryPurchaseView) {
    return {
      id: purchase.id,
      title: sceneryTitle(purchase.product),
      quantity: purchase.quantity,
      date: purchase.purchaseDate,
      sellerId: purchase.sellerId,
      sellerName: purchase.sellerName,
      price: purchase.price
    };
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

  function editPurchase(id: string) {
    editedPurchase = scenery.findPurchase(id);
    if (editedPurchase) purchaseOpen = true;
  }

  function confirmDeletePurchase(purchaseId: string) {
    const id = activeId;
    const purchase = scenery.findPurchase(purchaseId);
    if (!id || !purchase) return;
    confirmation = {
      title: m.track_purchase_delete_confirm_title(),
      message: m.track_purchase_delete_confirm_message({
        item: sceneryTitle(purchase.product),
        quantity: purchase.quantity
      }),
      action: m.track_purchase_delete(),
      failure: m.track_purchase_delete_failed(),
      run: () => scenery.deletePurchase(id, purchaseId)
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
      run: () => scenery.delete(id)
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
      run: () => scenery.removeProduct(id, product.id)
    };
  }

  async function handleConfirm() {
    const confirmed = confirmation;
    confirmation = null;
    if (!confirmed) return;
    const result = await confirmed.run();
    if (!result.ok) {
      console.error('[Scenery] Failed to delete:', result.error);
      toaster.error({ title: confirmed.failure });
    }
  }

  onMount(() => {
    void scenery.load();
    return drawers.onSaved('purchase', () => void scenery.load());
  });
  $effect(() => {
    if (!scenery.searchError) return;
    console.error('[Scenery] Failed to search:', scenery.searchError);
    toaster.error({ title: m.scenery_search_failed() });
  });
  onDestroy(() => scenery.cancelSearch());
</script>

<svelte:head>
  <title>{m.app_scenery()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <AccessoriesHeader title={m.app_scenery()} description={m.scenery_subtitle()}>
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
            onclick={() => addPurchase()}
          />
        </div>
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
        onSelect={(id) => void scenery.select(id)}
        onCreate={() => (createOpen = true)}
        onRename={() => (renameOpen = true)}
        onDelete={confirmDelete}
      />
    {/if}

    {#if scenery.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.scenery_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(scenery.error)}</p>
        <Button variant="outline" onclick={() => void scenery.load()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if isEmpty}
      <EmptyState
        icon={Trees}
        title={m.scenery_empty_title()}
        description={m.scenery_empty_message()}
        ctaLabel={m.scenery_add_first_product()}
        onCta={() => (addOpen = true)}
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
          onCta={() => (addOpen = true)}
        />
      {:else}
        <div class="space-y-3">
          <FilterBar
            bind:query={scenery.query}
            searchLabel={m.scenery_search()}
            groups={scenery.filters.groups}
            hasActiveFilters={scenery.hasActiveFilters}
            resultCount={scenery.items.length}
            onClear={() => scenery.clearFilters()}
          />
        </div>
        {#if scenery.items.length > 0}
          <SceneryTable
            groups={scenery.groups}
            onShow={(item) => (scenery.shownProductId = item.product.id)}
            onEditProduct={(item) => editProduct(item.product.id)}
            onEditQuantity={(item) => (toCount = item)}
            onRemove={confirmRemove}
          />
        {:else}
          <div
            class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
          >
            <p class="text-lg font-semibold">{m.depot_no_results()}</p>
            <Button variant="outline" onclick={() => scenery.clearFilters()}>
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
            onEdit={editPurchase}
            onDelete={confirmDeletePurchase}
          />
        {/key}
      </div>
    {/if}
  </div>
</div>

{#if addOpen}
  <AddSceneryDrawer onClose={() => (addOpen = false)} />
{/if}
<CreateInventoryDialog
  bind:open={createOpen}
  title={m.scenery_create_dialog_title()}
  descriptionPlaceholder={m.scenery_inventory_description_placeholder()}
  onCreate={(name, description) => scenery.create(name, description)}
/>
<RenameInventoryDialog
  bind:open={renameOpen}
  title={m.scenery_rename_dialog_title()}
  currentName={inventory?.name}
  onRename={async (newName) => {
    if (activeId) return scenery.rename(activeId, newName);
  }}
/>

<SceneryDetailsDrawer
  product={scenery.shownProduct}
  quantity={scenery.shownItem?.quantity ?? 0}
  purchases={scenery.shownPurchases.map(toRow)}
  onClose={() => (scenery.shownProductId = null)}
  onEditProduct={() => scenery.shownProductId && editProduct(scenery.shownProductId)}
  onAddPurchase={() => addPurchase(scenery.shownProductId ?? '')}
  onEditPurchase={editPurchase}
  onDeletePurchase={confirmDeletePurchase}
/>
<SceneryProductDrawer
  bind:open={productOpen}
  productId={editedProductId}
  onSaved={() => void scenery.load()}
/>
<SceneryPurchaseDrawer
  bind:open={purchaseOpen}
  inventoryId={activeId}
  purchase={editedPurchase}
  productId={purchasedProductId}
/>

{#if toCount && activeId}
  {const item = $derived(toCount)}
  {const inventoryId = $derived(activeId)}
  <QuantityDialog
    {item}
    onSave={(quantity) => scenery.setQuantity(inventoryId, item.product.id, quantity)}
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
