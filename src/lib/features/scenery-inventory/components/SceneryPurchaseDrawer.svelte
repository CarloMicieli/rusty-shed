<script lang="ts">
  import { untrack } from 'svelte';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import Pencil from '@lucide/svelte/icons/pencil';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { SceneryPurchaseView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { PurchaseFields } from '#lib/features/accessories/index.ts';
  import { totalPriceOf, unitPriceOf, type PaidTotal } from '#lib/utils/unit-price.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { sceneryPurchaseSchema } from '#lib/schemas/scenery-forms.ts';
  import type { SceneryPurchaseForm } from '#lib/schemas/scenery-forms.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getSceneryInventoryContext } from '../SceneryInventoryState.svelte';
  import { sceneryOption } from '../utils/scenery-items';
  import { SceneryPurchaseOptions } from './SceneryFormStates.svelte';
  import SceneryProductDrawer from './SceneryProductDrawer.svelte';

  interface Props {
    open?: boolean;
    /** Where it goes; without one, the first inventory is created */
    inventoryId: string | null;
    /** The purchase to edit; a new one is added when missing */
    purchase?: SceneryPurchaseView | null;
    /** The product already chosen for a new purchase */
    productId?: string;
  }

  let { open = $bindable(false), inventoryId, purchase = null, productId = '' }: Props = $props();

  const formId = $props.id();
  const scenery = getSceneryInventoryContext();
  const options = new SceneryPurchaseOptions();
  const validators = zod(sceneryPurchaseSchema());

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  let productOpen = $state(false);
  let editedProductId = $state<string | null>(null);

  /** Only the total is stored, while the form asks for the price of one unit */
  const paid = $derived<PaidTotal | null>(
    purchase && { quantity: purchase.quantity, total: purchase.price.amount }
  );

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(initialValues(), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  function initialValues(): SceneryPurchaseForm {
    return {
      sceneryId: purchase?.product.id ?? productId,
      quantity: purchase?.quantity ?? 1,
      price: paid && unitPriceOf(paid),
      currency: purchase?.price.currency ?? preferredCurrency(),
      sellerId: purchase?.sellerId ?? '',
      purchaseDate: purchase?.purchaseDate ?? today(getLocalTimeZone()).toString()
    };
  }

  $effect.pre(() => {
    if (!open) return;
    saveError = null;
    reset({ data: initialValues() });
  });

  $effect(() => {
    // What the load changes must not start it again
    if (open) untrack(() => void options.load());
  });

  function openProduct(id: string | null) {
    editedProductId = id;
    productOpen = true;
  }

  async function handleProductSaved(id: string) {
    // Whether or not the purchase is saved, the page shows the product as it is now
    void scenery.load();
    const result = await options.reloadProducts();
    if (result.ok) {
      $form.sceneryId = id;
    } else {
      console.error('[Scenery] Failed to load the products:', result.error);
      saveError = m.scenery_error_load_form();
    }
  }

  async function handleSubmit() {
    if (isSaving || options.isLoading || options.hasFailed) return;
    isSaving = true;
    saveError = null;
    await save();
    isSaving = false;
  }

  async function save() {
    const { valid, data } = await validateForm({ update: true });
    if (!valid) return;
    if (data.quantity === null || data.price === null) return;
    const result = await scenery.savePurchase(purchase?.id ?? null, {
      inventoryId,
      sceneryId: data.sceneryId,
      quantity: data.quantity,
      price: {
        amount: totalPriceOf(data.price, data.quantity, paid),
        currency: data.currency
      },
      sellerId: data.sellerId || null,
      purchaseDate: data.purchaseDate
    });
    if (result.ok) {
      open = false;
      return;
    }
    const reason = getErrorMessage(result.error);
    // A missing exchange rate can be worked around, and its message tells how
    saveError =
      result.error.kind === 'exchange_rate'
        ? reason
        : `${m.scenery_error_save_purchase()}: ${reason}`;
  }
</script>

<DrawerShell
  {open}
  onClose={() => !isSaving && (open = false)}
  size="md"
  hasChanges={isTainted($tainted)}
  labelledby="scenery-purchase-title"
  error={saveError}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="scenery-purchase-title"
      title={purchase ? m.scenery_purchase_edit() : m.scenery_purchase_add()}
      icon={ShoppingCart}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  <DrawerForm
    class="space-y-5"
    onSubmit={handleSubmit}
    isLoading={options.isLoading}
    hasFailed={options.hasFailed}
    onRetry={() => void options.load()}
  >
    <PurchaseFields
      id="scenery-purchase"
      products={options.products.map(sceneryOption)}
      sellers={options.sellers}
      {paid}
      bind:productId={$form.sceneryId}
      bind:quantity={$form.quantity}
      bind:unitPrice={$form.price}
      bind:currency={$form.currency}
      bind:sellerId={$form.sellerId}
      bind:purchaseDate={$form.purchaseDate}
      onAddProduct={() => openProduct(null)}
      addProductLabel={m.scenery_product_create()}
      errors={{
        productId: $errors.sceneryId?.[0],
        quantity: $errors.quantity?.[0],
        unitPrice: $errors.price?.[0],
        purchaseDate: $errors.purchaseDate?.[0]
      }}
      disabled={isSaving}
    >
      {#snippet productActions()}
        {#if $form.sceneryId}
          <Button
            type="button"
            variant="ghost"
            class="mt-1 h-11 px-2 text-muted-foreground md:h-9"
            disabled={isSaving}
            onclick={() => openProduct($form.sceneryId)}
          >
            <Pencil size={14} aria-hidden="true" />
            {m.scenery_product_edit()}
          </Button>
        {/if}
      {/snippet}
    </PurchaseFields>
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={purchase ? m.common_save() : m.track_purchase_submit()}
      onCancel={requestClose}
      submitting={isSaving}
      disabled={options.isLoading || options.hasFailed}
    />
  {/snippet}
</DrawerShell>

<SceneryProductDrawer
  bind:open={productOpen}
  productId={editedProductId}
  onSaved={(id) => void handleProductSaved(id)}
/>
