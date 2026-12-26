<script lang="ts">
  import { untrack } from 'svelte';
  import { fromAction } from 'svelte/attachments';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { purchaseErrorMessage } from '#lib/services/purchase-errors.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type {
    TrackProductView,
    TrackPurchaseView,
    SellerView,
    Currency,
    Manufacturer
  } from '#lib/bindings.ts';
  import { commands } from '#lib/bindings.ts';
  import { getTrackInventoryContext } from '#lib/features/track-inventory/index.ts';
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
  import { trackPurchaseSchema } from '#lib/schemas/track-purchase-form.ts';
  import { localeState } from '#lib/stores/locale.svelte.ts';

  interface Props {
    open?: boolean;
    inventoryId: string;
    /** The purchase to edit; a new one is added when missing */
    purchase?: TrackPurchaseView | null;
    onClose?: () => void;
    onPurchaseSaved?: () => void;
  }

  let {
    open = $bindable(false),
    inventoryId,
    purchase = null,
    onClose,
    onPurchaseSaved
  }: Props = $props();

  const service = getTrackInventoryContext();

  let products = $state<TrackProductView[]>([]);
  let sellers = $state<SellerView[]>([]);
  let manufacturers = $state<Manufacturer[]>([]);
  let loadingData = $state(false);
  let loadFailed = $state(false);
  let showCreateProduct = $state(false);
  let isSubmitting = $state(false);
  let asyncError = $state<string | null>(null);
  let formEl: HTMLFormElement | undefined = $state();

  /** When editing, the price field holds the total: it is what gets stored */
  function getInitialData() {
    if (purchase) {
      return {
        selectedProductId: purchase.track_product.track_id,
        quantity: purchase.quantity,
        priceAmount: purchase.price.amount as number | null,
        priceCurrency: purchase.price.currency,
        selectedSellerId: purchase.seller_id ?? '',
        purchaseDate: purchase.purchase_date
      };
    }
    return {
      selectedProductId: '',
      quantity: 1,
      priceAmount: null as number | null,
      priceCurrency: preferredCurrency(),
      selectedSellerId: '',
      purchaseDate: today(getLocalTimeZone()).toString()
    };
  }

  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const { form, errors, tainted, enhance, reset, isTainted } = superForm(getInitialData() as any, {
    SPA: true,
    dataType: 'json',
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    validators: zod(trackPurchaseSchema as any),
    onUpdate: async ({ form: fd, cancel }) => {
      if (!fd.valid) return;
      isSubmitting = true;
      asyncError = null;
      try {
        const values = {
          trackId: $form.selectedProductId,
          quantity: $form.quantity,
          sellerId: $form.selectedSellerId || null,
          purchaseDate: $form.purchaseDate
        };
        const amount = $form.priceAmount as number;
        const currency = $form.priceCurrency as Currency;
        if (purchase) {
          await service.updatePurchase({
            ...values,
            inventoryId,
            purchaseId: purchase.id,
            price: { amount, currency }
          });
        } else {
          await service.addPurchase({
            ...values,
            id: inventoryId,
            price: { amount: amount * $form.quantity, currency }
          });
        }

        try {
          await onPurchaseSaved?.();
        } catch {
          // callback errors must not block the drawer from closing
        }

        close();
      } catch (err) {
        console.error('Failed to save the purchase:', err);
        const fallback = purchase
          ? m.track_purchase_update_failed()
          : m.track_purchase_toast_error();
        asyncError = purchaseErrorMessage(err, err instanceof Error ? err.message : fallback);
        // Keep what was entered, so that it can be submitted again
        cancel();
      } finally {
        isSubmitting = false;
      }
    }
  });

  const hasChanges = $derived(isTainted($tainted));
  const formError = $derived(
    asyncError ??
      (($errors.selectedProductId?.[0] ??
        $errors.quantity?.[0] ??
        $errors.priceAmount?.[0] ??
        $errors.purchaseDate?.[0]) as string | undefined) ??
      null
  );

  $effect.pre(() => {
    if (open) {
      asyncError = null;
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      reset({ data: getInitialData() as any });
    }
  });

  $effect(() => {
    if (open) {
      // What the load changes must not start it again
      untrack(() => void loadData());
    }
  });

  async function loadData() {
    if (loadingData) return;
    loadingData = true;
    loadFailed = false;
    try {
      const [productsResult, sellersResult, manufacturersResult] = await Promise.all([
        commands.getRailwayTrackProducts(localeState.activeLocale),
        commands.getSellers(),
        commands.getManufacturers()
      ]);

      products = productsResult;
      sellers = sellersResult;
      manufacturers = manufacturersResult;
    } catch (err) {
      console.error('Failed to load data:', err);
      loadFailed = true;
    } finally {
      loadingData = false;
    }
  }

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
    products = await commands.getRailwayTrackProducts(localeState.activeLocale);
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

  {#if loadingData}
    <PurchaseLoadingState />
  {:else if loadFailed}
    <DrawerLoadError onRetry={() => void loadData()} />
  {:else}
    <form bind:this={formEl} {@attach fromAction(enhance)} class="contents">
      <!-- Hidden submit button to enable Enter-to-submit keyboard navigability -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <PurchaseFormFields
        {products}
        {sellers}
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
      disabled={loadingData || loadFailed}
    />
  {/snippet}
</DrawerShell>

<CreateProductDialog
  bind:open={showCreateProduct}
  manufacturers={manufacturers.map((mfr) => ({ id: mfr.id, name: mfr.name }))}
  onClose={() => (showCreateProduct = false)}
  onProductCreated={handleProductCreated}
/>
