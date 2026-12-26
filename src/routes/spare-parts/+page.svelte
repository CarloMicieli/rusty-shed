<script lang="ts">
  import { untrack } from 'svelte';
  import Bolt from '@lucide/svelte/icons/bolt';
  import Package from '@lucide/svelte/icons/package';
  import Plus from '@lucide/svelte/icons/plus';
  import type { SpareProductView, SparePurchaseView } from '#lib/bindings.ts';
  import { Button, EmptyState, Input, PageHeader, Skeleton } from '#lib/components/index.ts';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { getDashboardContext } from '#lib/features/dashboard/DashboardState.svelte.ts';
  import SpareProductDetailsDrawer from '#lib/features/spare-parts/components/SpareProductDetailsDrawer.svelte';
  import SpareProductDrawer from '#lib/features/spare-parts/components/SpareProductDrawer.svelte';
  import SpareProductTable from '#lib/features/spare-parts/components/SpareProductTable.svelte';
  import SparePurchaseDrawer from '#lib/features/spare-parts/components/SparePurchaseDrawer.svelte';
  import {
    setSparePartsContext,
    SparePartsState
  } from '#lib/features/spare-parts/SparePartsState.svelte.ts';
  import {
    spareProductTitle,
    sparePartsErrorMessage
  } from '#lib/features/spare-parts/utils/spare-parts.ts';
  import {
    getErrorMessage,
    type NormalizedError,
    type SafeResult
  } from '#lib/shared/domain/index.ts';
  import { financeState } from '#lib/state/finance.svelte.ts';
  import { recordedPurchases } from '#lib/features/purchases/recordedPurchases.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';

  interface Confirmation {
    title: string;
    message: string;
    action: string;
    /** What to say when it fails */
    failure: (error: NormalizedError) => string;
    run: () => Promise<SafeResult<unknown>>;
  }

  const spareParts = new SparePartsState();
  setSparePartsContext(spareParts);
  const dashboard = getDashboardContext();

  const products = $derived(spareParts.products);
  const history = $derived(spareParts.history);

  let productOpen = $state(false);
  let editedProduct = $state.raw<SpareProductView | null>(null);
  let purchaseOpen = $state(false);
  let editedPurchase = $state.raw<SparePurchaseView | null>(null);
  let purchasedProductId = $state('');
  let confirmation = $state.raw<Confirmation | null>(null);

  // The layout reloads the due list after a service is logged, from any page through the Add
  // menu, so a new list is the signal that some pieces may have been used; others may have been
  // bought from there
  $effect(() => {
    void dashboard.dueMaintenance;
    void recordedPurchases.count;
    untrack(() => void spareParts.load());
  });
  $effect(() => {
    if (!spareParts.historyError) return;
    console.error('[SpareParts] Failed to load the product:', spareParts.historyError);
    toaster.error({ title: m.spare_parts_error_load() });
  });

  function editProduct(product: SpareProductView | null) {
    editedProduct = product;
    productOpen = true;
  }

  function openPurchase(productId = '', purchase: SparePurchaseView | null = null) {
    purchasedProductId = productId;
    editedPurchase = purchase;
    purchaseOpen = true;
  }

  function editPurchase(id: string) {
    const purchase = spareParts.findPurchase(id);
    if (purchase && history) openPurchase(history.product.id, purchase);
  }

  function confirmDeletePurchase(id: string) {
    const purchase = spareParts.findPurchase(id);
    if (!purchase || !history) return;
    const { product } = history;
    confirmation = {
      title: m.track_purchase_delete_confirm_title(),
      message: m.spare_parts_purchase_delete_message({
        item: `${purchase.quantity} × ${product.name}`,
        pieces: purchase.quantity * purchase.packageSize
      }),
      action: m.track_purchase_delete(),
      failure: (err) => sparePartsErrorMessage(err, m.track_purchase_delete_failed()),
      run: async () => {
        const result = await spareParts.deletePurchase(product.id, id);
        if (result.ok) void financeState.refresh();
        return result;
      }
    };
  }

  function confirmDeleteProduct(product: SpareProductView) {
    confirmation = {
      title: m.spare_parts_product_delete_title(),
      message: spareProductTitle(product),
      action: m.spare_parts_product_delete(),
      failure: (err) =>
        err.kind === 'conflict'
          ? m.spare_parts_product_in_use()
          : sparePartsErrorMessage(err, m.spare_parts_product_delete_failed()),
      run: () => spareParts.deleteProduct(product.id)
    };
  }

  async function handleConfirm() {
    const confirmed = confirmation;
    confirmation = null;
    if (!confirmed) return;
    const result = await confirmed.run();
    if (!result.ok) {
      console.error('[SpareParts] Failed to delete:', result.error);
      toaster.error({ title: confirmed.failure(result.error) });
    }
  }
</script>

<svelte:head>
  <title>{m.app_spare_parts()}</title>
</svelte:head>

<div class="mb-10 flex flex-col">
  <div
    class="-mx-4 -mt-4 border-b border-border bg-card/50 px-4 py-3 md:px-6 md:py-4 lg:-mx-8 lg:-mt-8"
  >
    <PageHeader
      compact
      title={m.app_spare_parts()}
      subtitle={m.app_nav_group_workshop()}
      description={m.spare_parts_subtitle()}
    >
      {#snippet actions()}
        {#if products && products.length > 0}
          <div class="flex items-center gap-1">
            <Button variant="rusty" class="h-11 md:h-9" onclick={() => openPurchase()}>
              <Plus size={18} aria-hidden="true" />
              {m.track_inventory_detail_add_purchase()}
            </Button>
            <ActionMenu
              label={m.maintenance_more_actions()}
              actions={[
                {
                  label: m.scenery_product_create(),
                  icon: Package,
                  onSelect: () => editProduct(null)
                }
              ]}
            />
          </div>
        {/if}
      {/snippet}
    </PageHeader>
  </div>

  <div class="space-y-4 pt-4 md:pt-6">
    {#if spareParts.error}
      <div
        class="space-y-4 rounded-lg border border-destructive/30 bg-destructive/10 p-8 text-center"
        role="alert"
      >
        <p class="font-semibold text-destructive">{m.spare_parts_error_load()}</p>
        <p class="text-sm text-muted-foreground">{getErrorMessage(spareParts.error)}</p>
        <Button variant="outline" onclick={() => void spareParts.load()}>
          {m.maintenance_error_retry()}
        </Button>
      </div>
    {:else if !products}
      <div class="space-y-3" role="status" aria-label={m.spare_parts_loading()}>
        {#each { length: 6 }, i (i)}
          <Skeleton class="h-16 w-full" />
        {/each}
      </div>
    {:else if products.length === 0}
      <EmptyState
        icon={Bolt}
        title={m.spare_parts_empty_title()}
        description={m.spare_parts_empty_message()}
        ctaLabel={m.scenery_product_create()}
        onCta={() => editProduct(null)}
      />
    {:else}
      <Input
        type="search"
        class="h-11 w-full md:h-9 md:max-w-xl"
        aria-label={m.spare_parts_search()}
        placeholder={m.spare_parts_search()}
        bind:value={spareParts.query}
      />
      {#if spareParts.found.length > 0}
        <SpareProductTable
          products={spareParts.found}
          onShow={(product) => void spareParts.show(product.id)}
          onAddPurchase={(product) => openPurchase(product.id)}
          onEdit={editProduct}
          onDelete={confirmDeleteProduct}
        />
      {:else}
        <div
          class="flex flex-col items-center gap-3 rounded-xl border border-dashed border-border bg-card p-8 text-center"
        >
          <p class="text-lg font-semibold">{m.depot_no_results()}</p>
          <Button variant="outline" onclick={() => (spareParts.query = '')}>
            {m.collection_clear_filters()}
          </Button>
        </div>
      {/if}
    {/if}
  </div>
</div>

<SpareProductDetailsDrawer
  {history}
  onClose={() => spareParts.closeDetails()}
  onEditProduct={() => history && editProduct(history.product)}
  onAddPurchase={() => history && openPurchase(history.product.id)}
  onEditPurchase={editPurchase}
  onDeletePurchase={confirmDeletePurchase}
/>
<SpareProductDrawer
  bind:open={productOpen}
  product={editedProduct}
  onSaved={() => void spareParts.load()}
/>
<SparePurchaseDrawer
  bind:open={purchaseOpen}
  purchase={editedPurchase}
  productId={purchasedProductId}
  onSaved={() => void financeState.refresh()}
/>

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
