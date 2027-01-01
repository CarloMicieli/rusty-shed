<script lang="ts">
  import { purchaseFailureMessage } from '#lib/services/purchase-errors.ts';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { onMount, untrack } from 'svelte';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import type { Currency } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import FormDialog from '#lib/components/FormDialog.svelte';
  import { trackChanges } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import { toaster } from '#lib/toaster.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { createSellerOptions } from '../FormOptions.svelte';
  import { getWishlistContext } from '../WishlistState.svelte';
  import PurchasePaymentFields from './PurchasePaymentFields.svelte';

  interface Props {
    /** Mount the dialog again to start from an empty form */
    open: boolean;
    wishlistId: string;
    wishlistItemId: string;
    itemName: string;
    initialPriceAmount?: number | null;
    /** Those of the wishlist item, which go with the model */
    initialNotes?: string | null;
    onClose: () => void;
    /** The model is now in the collection too, which has to be loaded again */
    onSuccess: () => void;
  }

  let {
    open,
    wishlistId,
    wishlistItemId,
    itemName,
    initialPriceAmount = null,
    initialNotes = null,
    onClose,
    onSuccess
  }: Props = $props();

  const wishlistState = getWishlistContext();
  const sellers = createSellerOptions();
  onMount(() => void sellers.load());

  // ── Form state ───────────────────────────────────────────────────────────────
  let priceAmount = $state<number | null>(untrack(() => initialPriceAmount));
  let priceCurrency = $state<Currency>(preferredCurrency());
  let purchaseDate = $state(todayIsoDate());
  let selectedSellerId = $state('');
  let selectedPurchaseCondition = $state<string | null>(null);
  let selectedModelCondition = $state<string | null>(null);
  let selectedBoxCondition = $state<string | null>(null);
  let notes = $state(untrack(() => initialNotes ?? ''));
  const changes = trackChanges(() => ({
    priceAmount,
    priceCurrency,
    purchaseDate,
    selectedSellerId,
    selectedPurchaseCondition,
    selectedModelCondition,
    selectedBoxCondition,
    notes
  }));
  let isSubmitting = $state(false);
  let isSubmitted = $state(false);
  let error = $state<string | null>(null);

  // ── Computed today's date for max date validation ────────────────────────────
  const today = todayIsoDate();

  // A text that can't be read is not a number: the field tells it by itself
  const priceError = $derived(
    isSubmitted && priceAmount !== null && priceAmount < 0
      ? m.track_purchase_validation_price()
      : undefined
  );
  const dateError = $derived(
    isSubmitted && purchaseDate > today
      ? m.purchase_dialog_error_future_date_forbidden()
      : undefined
  );

  // ── Submit ────────────────────────────────────────────────────────────────────
  async function handleSubmit(e: SubmitEvent & { currentTarget: HTMLFormElement }) {
    e.preventDefault();
    error = null;
    isSubmitted = true;

    if (Number.isNaN(priceAmount) || priceError || dateError) {
      void focusFirstError(e.currentTarget);
      return;
    }

    isSubmitting = true;
    const result = await wishlistState.purchaseItem({
      wishlistId,
      wishlistItemId,
      // Zero means that the price is not known
      priceAmount: priceAmount ?? 0,
      priceCurrency,
      purchaseDate,
      sellerId: selectedSellerId || null,
      purchaseCondition: selectedPurchaseCondition,
      modelCondition: selectedModelCondition,
      boxCondition: selectedBoxCondition,
      notes
    });
    isSubmitting = false;

    if (!result.ok) {
      console.error('[Wishlist] Failed to save the purchase:', result.error);
      error = purchaseFailureMessage(result.error, m.purchase_dialog_error_save_failed());
      return;
    }
    toaster.success(m.purchase_dialog_success(), { duration: 2000 });
    onSuccess();
  }
</script>

<FormDialog
  {open}
  hasChanges={changes.hasChanges}
  isBusy={isSubmitting}
  {onClose}
  class="max-h-[calc(100dvh-2rem)] overflow-y-auto"
>
  {#snippet children({ requestClose })}
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <ShoppingCart size={20} class="text-primary" aria-hidden="true" />
        {m.purchase_dialog_title()}
      </Dialog.Title>
      <Dialog.Description>{itemName}</Dialog.Description>
    </Dialog.Header>

    <form novalidate onsubmit={handleSubmit} class="space-y-5">
      <PurchasePaymentFields
        bind:priceAmount
        bind:priceCurrency
        bind:purchaseDate
        bind:selectedSellerId
        bind:selectedPurchaseCondition
        bind:selectedModelCondition
        bind:selectedBoxCondition
        bind:notes
        sellers={sellers.items}
        sellersError={sellers.hasFailed ? m.wishlist_price_error_load_sellers() : undefined}
        {priceError}
        {dateError}
        {isSubmitting}
        {today}
      />

      {#if error}
        <p
          class="rounded-lg border border-destructive/30 bg-destructive/10 px-4 py-3 text-sm text-destructive"
          role="alert"
        >
          {error}
        </p>
      {/if}

      <div class="flex justify-end gap-3">
        <Button
          type="button"
          variant="ghost"
          class="h-11 md:h-9"
          disabled={isSubmitting}
          onclick={requestClose}
        >
          {m.purchase_dialog_cancel()}
        </Button>
        <Button type="submit" class="h-11 md:h-9" disabled={isSubmitting}>
          {#if isSubmitting}
            <Loader2 size={16} class="animate-spin" aria-hidden="true" />
          {/if}
          {m.purchase_dialog_submit()}
        </Button>
      </div>
    </form>
  {/snippet}
</FormDialog>
