<script lang="ts">
  import { untrack } from 'svelte';
  import { fromAction } from 'svelte/attachments';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { TrackPurchaseView } from '#lib/bindings.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getTrackInventoryContext } from '../TrackInventoryState.svelte';
  import { TrackPurchaseOptions } from './TrackPurchaseOptions.svelte';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerForm
  } from '#lib/components/drawer/index.ts';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import TrackProductDrawer from './TrackProductDrawer.svelte';
  import { PurchaseFields } from '#lib/features/accessories/index.ts';
  import { totalPriceOf, unitPriceOf, type PaidTotal } from '#lib/utils/unit-price.ts';
  import { trackOption } from '../utils/track-items';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import {
    trackPurchaseSchema,
    type TrackPurchaseFormData
  } from '#lib/schemas/track-purchase-form.ts';

  interface Props {
    open?: boolean;
    /** Where it goes; without one, the first inventory is created */
    inventoryId: string | null;
    /** The purchase to edit; a new one is added when missing */
    purchase?: TrackPurchaseView | null;
    /** The product already chosen for a new purchase */
    productId?: string;
    onClose?: () => void;
  }

  let {
    open = $bindable(false),
    inventoryId,
    purchase = null,
    productId = '',
    onClose
  }: Props = $props();

  const tracks = getTrackInventoryContext();
  const options = new TrackPurchaseOptions();

  let showCreateProduct = $state(false);
  let isSubmitting = $state(false);
  let asyncError = $state<string | null>(null);

  /** Only the total is stored, while the form asks for the price of one piece */
  const paid = $derived<PaidTotal | null>(
    purchase && { quantity: purchase.quantity, total: purchase.price.amount }
  );

  function getInitialData(): TrackPurchaseFormData {
    if (purchase && paid) {
      return {
        selectedProductId: purchase.track_product.track_id,
        quantity: purchase.quantity,
        priceAmount: unitPriceOf(paid),
        priceCurrency: purchase.price.currency,
        selectedSellerId: purchase.seller_id ?? '',
        purchaseDate: purchase.purchase_date
      };
    }
    return {
      selectedProductId: productId,
      quantity: 1,
      priceAmount: null,
      priceCurrency: preferredCurrency(),
      selectedSellerId: '',
      purchaseDate: today(getLocalTimeZone()).toString()
    };
  }

  const { form, errors, tainted, enhance, reset, isTainted } = superForm(getInitialData(), {
    SPA: true,
    dataType: 'json',
    validators: zod(trackPurchaseSchema),
    onUpdate: async ({ form: fd, cancel }) => {
      const { selectedProductId: trackId, quantity, priceAmount, purchaseDate } = $form;
      if (!fd.valid || quantity === null || priceAmount === null || isSubmitting) return;
      isSubmitting = true;
      asyncError = null;
      const values = {
        trackId,
        quantity,
        sellerId: $form.selectedSellerId || null,
        purchaseDate
      };
      const currency = $form.priceCurrency;
      const result =
        purchase && inventoryId
          ? await tracks.updatePurchase({
              ...values,
              inventoryId,
              purchaseId: purchase.id,
              price: { amount: totalPriceOf(priceAmount, quantity, paid), currency }
            })
          : await tracks.addPurchase({
              ...values,
              id: inventoryId,
              unitPrice: { amount: priceAmount, currency }
            });
      isSubmitting = false;

      if (result.ok) {
        close();
        return;
      }
      const failure = purchase ? m.track_purchase_update_failed() : m.track_purchase_toast_error();
      const reason = getErrorMessage(result.error);
      // A missing exchange rate can be worked around, and its message tells how
      asyncError = result.error.kind === 'exchange_rate' ? reason : `${failure}: ${reason}`;
      // Keep what was entered, so that it can be submitted again
      cancel();
    }
  });

  const hasChanges = $derived(isTainted($tainted));

  $effect.pre(() => {
    if (open) {
      asyncError = null;
      reset({ data: getInitialData() });
    }
  });

  $effect(() => {
    if (open) {
      // What the load changes must not start it again
      untrack(() => void options.load());
    }
  });

  function close() {
    open = false;
    onClose?.();
  }

  /** The user can't leave while the purchase is being saved */
  function handleClose() {
    if (!isSubmitting) close();
  }

  async function handleProductCreated(productId: string) {
    showCreateProduct = false;
    // Only the products changed; the rest of the form stays as it is
    const result = await options.reloadProducts();
    if (!result.ok) {
      asyncError = m.scenery_error_load_form();
      return;
    }
    $form.selectedProductId = productId;
  }
</script>

<DrawerShell
  {open}
  onClose={handleClose}
  size="md"
  {hasChanges}
  labelledby="add-purchase-title"
  error={asyncError}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="add-purchase-title"
      title={purchase ? m.track_purchase_edit_title() : m.track_purchase_dialog_title()}
      icon={ShoppingCart}
      onClose={requestClose}
      disabled={isSubmitting}
    />
  {/snippet}

  <DrawerForm
    {@attach fromAction(enhance)}
    class="space-y-5"
    isLoading={options.isLoading}
    hasFailed={options.hasFailed}
    onRetry={() => void options.load()}
  >
    <PurchaseFields
      id="track-purchase"
      products={options.products.map(trackOption)}
      sellers={options.sellers}
      {paid}
      bind:productId={$form.selectedProductId}
      bind:quantity={$form.quantity}
      bind:unitPrice={$form.priceAmount}
      bind:currency={$form.priceCurrency}
      bind:sellerId={$form.selectedSellerId}
      bind:purchaseDate={$form.purchaseDate}
      productLabel={m.track_purchase_field_product()}
      productPlaceholder={m.track_purchase_field_product_placeholder()}
      onAddProduct={() => (showCreateProduct = true)}
      addProductLabel={m.track_purchase_create_product()}
      errors={{
        productId: $errors.selectedProductId?.[0],
        quantity: $errors.quantity?.[0],
        unitPrice: $errors.priceAmount?.[0],
        purchaseDate: $errors.purchaseDate?.[0]
      }}
      disabled={isSubmitting}
    />
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={purchase ? m.common_save() : m.track_purchase_submit()}
      onCancel={requestClose}
      submitting={isSubmitting}
      disabled={options.isLoading || options.hasFailed}
    />
  {/snippet}
</DrawerShell>

<TrackProductDrawer
  bind:open={showCreateProduct}
  manufacturers={options.manufacturers}
  onClose={() => (showCreateProduct = false)}
  onSaved={handleProductCreated}
/>
