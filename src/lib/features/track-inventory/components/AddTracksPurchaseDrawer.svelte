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
    DrawerLoadError
  } from '#lib/components/drawer/index.ts';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import CreateProductDialog from './CreateProductDialog.svelte';
  import PurchaseFormFields from './PurchaseFormFields.svelte';
  import { PurchaseLoadingState } from '#lib/features/accessories/index.ts';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import {
    trackPurchaseSchema,
    type TrackPurchaseFormData
  } from '#lib/schemas/track-purchase-form.ts';

  interface Props {
    open?: boolean;
    inventoryId: string;
    /** The purchase to edit; a new one is added when missing */
    purchase?: TrackPurchaseView | null;
    onClose?: () => void;
  }

  let { open = $bindable(false), inventoryId, purchase = null, onClose }: Props = $props();

  const tracks = getTrackInventoryContext();
  const options = new TrackPurchaseOptions();

  let showCreateProduct = $state(false);
  let isSubmitting = $state(false);
  let asyncError = $state<string | null>(null);
  let formEl: HTMLFormElement | undefined = $state();

  /** When editing, the price field holds the total: it is what gets stored */
  function getInitialData(): TrackPurchaseFormData {
    if (purchase) {
      return {
        selectedProductId: purchase.track_product.track_id,
        quantity: purchase.quantity,
        priceAmount: purchase.price.amount,
        priceCurrency: purchase.price.currency,
        selectedSellerId: purchase.seller_id ?? '',
        purchaseDate: purchase.purchase_date
      };
    }
    return {
      selectedProductId: '',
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
      if (!fd.valid || isSubmitting) return;
      isSubmitting = true;
      asyncError = null;
      const values = {
        trackId,
        quantity,
        sellerId: $form.selectedSellerId || null,
        purchaseDate
      };
      const amount = priceAmount ?? 0;
      const currency = $form.priceCurrency;
      const result = purchase
        ? await tracks.updatePurchase({
            ...values,
            inventoryId,
            purchaseId: purchase.id,
            price: { amount, currency }
          })
        : await tracks.addPurchase({
            ...values,
            id: inventoryId,
            price: { amount: amount * quantity, currency }
          });
      isSubmitting = false;

      if (result.ok) {
        close();
        return;
      }
      console.error('[Tracks] Failed to save the purchase:', result.error);
      const failure = purchase ? m.track_purchase_update_failed() : m.track_purchase_toast_error();
      const reason = getErrorMessage(result.error);
      // A missing exchange rate can be worked around, and its message tells how
      asyncError = result.error.kind === 'exchange_rate' ? reason : `${failure}: ${reason}`;
      // Keep what was entered, so that it can be submitted again
      cancel();
    }
  });

  const hasChanges = $derived(isTainted($tainted));
  const formError = $derived(
    asyncError ??
      $errors.selectedProductId?.[0] ??
      $errors.quantity?.[0] ??
      $errors.priceAmount?.[0] ??
      $errors.purchaseDate?.[0] ??
      null
  );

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

  function handleSubmit() {
    formEl?.requestSubmit();
  }
</script>

<DrawerShell
  {open}
  onClose={handleClose}
  size="xl"
  {hasChanges}
  labelledby="add-purchase-title"
  error={formError}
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

  {#if options.isLoading}
    <PurchaseLoadingState />
  {:else if options.hasFailed}
    <DrawerLoadError onRetry={() => void options.load()} />
  {:else}
    <form bind:this={formEl} {@attach fromAction(enhance)} class="contents">
      <!-- Hidden submit button to enable Enter-to-submit keyboard navigability -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <PurchaseFormFields
        products={options.products}
        sellers={options.sellers}
        priceIsTotal={purchase !== null}
        bind:selectedProductId={$form.selectedProductId}
        bind:quantity={$form.quantity}
        bind:priceAmount={$form.priceAmount}
        bind:priceCurrency={$form.priceCurrency}
        bind:selectedSellerId={$form.selectedSellerId}
        bind:purchaseDate={$form.purchaseDate}
        submitting={isSubmitting}
        onCreateProduct={() => (showCreateProduct = true)}
      />
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.track_purchase_cancel()}
      submitLabel={purchase ? m.common_save() : m.track_purchase_submit()}
      onCancel={requestClose}
      onSubmit={handleSubmit}
      submitting={isSubmitting}
      disabled={options.isLoading || options.hasFailed}
    />
  {/snippet}
</DrawerShell>

<CreateProductDialog
  bind:open={showCreateProduct}
  manufacturers={options.manufacturers.map((mfr) => ({ id: mfr.id, name: mfr.name }))}
  onClose={() => (showCreateProduct = false)}
  onProductCreated={handleProductCreated}
/>
