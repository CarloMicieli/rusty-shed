<script lang="ts">
  import { purchaseErrorMessage } from '#lib/services/purchase-errors.ts';
  import { currencySchema } from '#lib/schemas/common.ts';
  import { onMount, untrack } from 'svelte';
  import X from '@lucide/svelte/icons/x';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { commands } from '#lib/bindings.ts';
  import { collectionState } from '#lib/features/collection/CollectionState.svelte.ts';
  import type { Currency, SellerView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import PurchasePaymentFields from './PurchasePaymentFields.svelte';

  interface Props {
    open: boolean;
    wishlistId: string;
    wishlistItemId: string;
    itemName: string;
    initialPriceAmount?: number | null;
    onClose: () => void;
    onSuccess: () => void;
  }

  let {
    open,
    wishlistId,
    wishlistItemId,
    itemName,
    initialPriceAmount = null,
    onClose,
    onSuccess
  }: Props = $props();

  // ── Form state ───────────────────────────────────────────────────────────────
  let priceAmount = $state<number | null>(untrack(() => initialPriceAmount));
  let priceCurrency = $state<Currency>('EUR');
  let purchaseDate = $state(todayIsoDate());
  let selectedSellerId = $state('');
  let selectedPurchaseCondition = $state('');
  let selectedModelCondition = $state('');
  let selectedBoxCondition = $state('');
  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  // ── Data state ───────────────────────────────────────────────────────────────
  let sellers = $state<SellerView[]>([]);
  let loadingSellers = $state(false);

  // ── Computed today's date for max date validation ────────────────────────────
  const today = todayIsoDate();

  // ── Load initial data ─────────────────────────────────────────────────────────
  onMount(async () => {
    loadingSellers = true;
    try {
      const [sellersResult, settingsResult]: [unknown, unknown] = await Promise.all([
        commands.getSellers(),
        commands.getSettings()
      ]);
      if (Array.isArray(sellersResult)) {
        sellers = sellersResult;
      } else if (
        sellersResult &&
        typeof sellersResult === 'object' &&
        'status' in sellersResult &&
        sellersResult.status === 'ok' &&
        'data' in sellersResult &&
        Array.isArray(sellersResult.data)
      ) {
        sellers = sellersResult.data as SellerView[];
      } else {
        sellers = [];
      }
      const settings =
        settingsResult &&
        typeof settingsResult === 'object' &&
        'status' in settingsResult &&
        settingsResult.status === 'ok' &&
        'data' in settingsResult
          ? (settingsResult.data as { currency?: string })
          : (settingsResult as { currency?: string });
      priceCurrency = currencySchema.catch('EUR').parse(settings.currency);
    } catch (e) {
      console.warn('Failed to load purchase dialog data', e);
    } finally {
      loadingSellers = false;
    }
  });

  // ── Reset form on close ───────────────────────────────────────────────────────
  function resetForm() {
    priceAmount = null;
    purchaseDate = todayIsoDate();
    selectedSellerId = '';
    selectedPurchaseCondition = '';
    selectedModelCondition = '';
    selectedBoxCondition = '';
    error = null;
    isSubmitting = false;
  }

  function handleClose() {
    if (isSubmitting) return;
    resetForm();
    onClose();
  }

  function handleKeydown(e: KeyboardEvent) {
    // An open list or calendar takes the key first
    if (e.key === 'Escape' && !e.defaultPrevented && open && !isSubmitting) {
      handleClose();
    }
  }

  // ── Submit ────────────────────────────────────────────────────────────────────
  async function handleSubmit(e: Event) {
    e.preventDefault();
    error = null;

    if (priceAmount === null || priceAmount < 0) {
      error = m.purchase_dialog_error_price_required();
      return;
    }

    // The field tells that the text can't be read
    if (Number.isNaN(priceAmount)) return;

    const amountCents = priceAmount;

    if (purchaseDate > today) {
      error = m.purchase_dialog_error_future_date_forbidden();
      return;
    }

    isSubmitting = true;
    try {
      const result: unknown = await commands.purchaseWishlistItem({
        wishlistId,
        wishlistItemId,
        priceAmount: amountCents as number,
        priceCurrency,
        purchaseDate,
        sellerId: selectedSellerId || null,
        purchaseCondition: selectedPurchaseCondition || null,
        modelCondition: selectedModelCondition || null,
        boxCondition: selectedBoxCondition || null
      });
      if (
        result !== null &&
        typeof result === 'object' &&
        'status' in result &&
        result.status === 'error' &&
        'error' in result
      ) {
        throw result.error;
      }

      // The model is now in the collection too, whose pages keep what they have loaded
      void collectionState.forceRefresh();
      resetForm();
      onSuccess();
    } catch (e) {
      console.error('Purchase failed:', e);
      error = purchaseErrorMessage(e, m.purchase_dialog_error_save_failed());
    } finally {
      isSubmitting = false;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- Overlay -->
  <div
    class="fixed inset-0 z-[100] bg-black/80 backdrop-blur-md transition-all duration-300"
    onclick={handleClose}
    aria-hidden="true"
  ></div>

  <!-- Dialog -->
  <div
    class="fixed top-1/2 left-1/2 z-[101] w-full max-w-lg -translate-x-1/2 -translate-y-1/2 p-4"
    role="dialog"
    aria-modal="true"
    aria-labelledby="purchase-dialog-title"
  >
    <div
      class="flex flex-col overflow-hidden rounded-2xl border border-amber-500/20 bg-layout-surface shadow-2xl"
    >
      <!-- Header -->
      <div class="flex items-center justify-between border-b border-white/5 p-6">
        <div class="flex items-center gap-3">
          <div
            class="flex h-10 w-10 items-center justify-center rounded-xl bg-amber-500/10 text-amber-500"
          >
            <ShoppingCart size={20} />
          </div>
          <div>
            <h2 id="purchase-dialog-title" class="text-xl font-bold tracking-tight text-zinc-100">
              {m.purchase_dialog_title()}
            </h2>
            <p class="truncate text-sm text-zinc-500">{itemName}</p>
          </div>
        </div>
        <button
          onclick={handleClose}
          class="rounded-lg p-2 text-zinc-500 transition-colors hover:bg-white/5 hover:text-white"
          disabled={isSubmitting}
          type="button"
          aria-label={m.purchase_dialog_cancel()}
        >
          <X size={20} />
        </button>
      </div>

      <!-- Form -->
      <div class="p-6">
        {#if loadingSellers}
          <div class="flex items-center justify-center py-10">
            <Loader2 size={28} class="animate-spin text-amber-500" />
          </div>
        {:else}
          <form onsubmit={handleSubmit} class="space-y-5">
            <PurchasePaymentFields
              bind:priceAmount
              bind:priceCurrency
              bind:purchaseDate
              bind:selectedSellerId
              bind:selectedPurchaseCondition
              bind:selectedModelCondition
              bind:selectedBoxCondition
              {sellers}
              {isSubmitting}
              {today}
            />

            <!-- Error message -->
            {#if error}
              <p
                class="rounded-xl border border-red-500/20 bg-red-500/10 px-4 py-3 text-sm text-red-400"
              >
                {error}
              </p>
            {/if}

            <!-- Actions -->
            <div class="flex justify-end gap-3 pt-2">
              <button
                type="button"
                onclick={handleClose}
                disabled={isSubmitting}
                class="rounded-xl border border-white/10 bg-transparent px-5 py-2.5 text-sm font-bold text-zinc-400 transition-colors hover:bg-white/5 hover:text-white disabled:opacity-50"
              >
                {m.purchase_dialog_cancel()}
              </button>
              <button
                type="submit"
                disabled={isSubmitting}
                class="flex items-center gap-2 rounded-xl bg-amber-500 px-5 py-2.5 text-sm font-bold text-black transition-colors hover:bg-amber-400 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {#if isSubmitting}
                  <Loader2 size={16} class="animate-spin" />
                {/if}
                {m.purchase_dialog_submit()}
              </button>
            </div>
          </form>
        {/if}
      </div>
    </div>
  </div>
{/if}
