<script lang="ts">
  import { getLocalTimeZone, today } from '@internationalized/date';
  import * as m from '#lib/paraglide/messages.js';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ReceiptText from '@lucide/svelte/icons/receipt-text';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';
  import { FormCurrency, FormPrice } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import ConditionFields from './ConditionFields.svelte';
  import PreorderFields from './PreorderFields.svelte';
  import PurchaseTypeToggle from './PurchaseTypeToggle.svelte';
  import type { SellerView } from '#lib/bindings.ts';
  import type { PurchaseFormState } from '#lib/features/collecting/types/AddModelFormTypes.ts';
  import { SellerSelect } from '#lib/features/quick-add/index.ts';

  interface Props {
    /** Purchase state bound two-way */
    purchase: PurchaseFormState;
    /** Available sellers for dropdown */
    sellers: SellerView[];
    /** Whether section is expanded */
    expanded: boolean;
    /** Toggle expanded state */
    onToggle: () => void;
    /** Optional quick-add callback for the seller select */
    onQuickAddSeller?: () => void;
  }

  let {
    purchase = $bindable(),
    sellers,
    expanded = $bindable(),
    onToggle,
    onQuickAddSeller
  }: Props = $props();

  const labelClass = 'text-[10px] font-bold text-muted-foreground uppercase';

  /** What is saved when nobody opens the section: the date is today's unless another is chosen */
  const summary = $derived.by(() => {
    const isPreorder = purchase.purchaseType === 'PREORDER';
    const isToday = !purchase.purchaseDate || purchase.purchaseDate === todayIsoDate();
    const date = isToday ? '' : regionalManager.formatDate(purchase.purchaseDate);
    const day = isPreorder
      ? isToday
        ? m.add_model_preorder_today()
        : m.add_model_preorder_on({ date })
      : isToday
        ? m.add_model_purchase_today()
        : m.add_model_purchase_on({ date });
    const amount = isPreorder ? purchase.preorderTotalAmount : purchase.priceAmount;
    const currency = (isPreorder && purchase.preorderTotalCurrency) || purchase.priceCurrency;
    const price = amount
      ? regionalManager.formatCurrencyWith(amount, currency)
      : m.add_model_no_price();
    return `${day} · ${price}`;
  });

  function changeType(isPreorder: boolean) {
    purchase.purchaseType = isPreorder ? 'PREORDER' : 'STANDARD';
    // A hidden field must not stop the form
    if (isPreorder) {
      if (Number.isNaN(purchase.priceAmount)) purchase.priceAmount = null;
      return;
    }
    if (Number.isNaN(purchase.depositAmount)) purchase.depositAmount = null;
    if (Number.isNaN(purchase.preorderTotalAmount)) purchase.preorderTotalAmount = null;
  }
</script>

<div class="purchase-section overflow-hidden rounded-lg border border-border bg-card">
  <!-- Section Header -->
  <button
    type="button"
    class="flex min-h-11 w-full items-center justify-between px-4 py-3 text-left transition-all duration-300 hover:bg-muted"
    onclick={onToggle}
    aria-expanded={expanded}
  >
    <div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
      <ReceiptText size={14} class="shrink-0 text-muted-foreground" />
      <p class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase">
        {m.add_model_section_purchase()}
      </p>
      <span class="text-xs text-muted-foreground">{summary}</span>
    </div>
    <ChevronDown
      size={16}
      class={`text-muted-foreground transition-transform duration-300 ${expanded ? 'rotate-180' : ''}`}
    />
  </button>

  <!-- Section Content -->
  {#if expanded}
    <div class="space-y-4 border-t border-border px-4 py-4">
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <!-- Seller -->
        <SellerSelect
          id="seller"
          label="{m.add_model_seller()} {m.add_model_optional()}"
          {sellers}
          bind:value={purchase.sellerId}
          onQuickAdd={onQuickAddSeller}
        />

        <PurchaseTypeToggle
          isPreorder={purchase.purchaseType === 'PREORDER'}
          onChange={changeType}
        />

        <!-- Purchase Date (label changes for preorders) -->
        <div>
          <label for="purchase-date" class={labelClass}>
            {purchase.purchaseType === 'PREORDER'
              ? m.add_model_preorder_date()
              : m.add_model_purchase_date()}
            {m.add_model_optional()}
          </label>
          <DatePickerInput
            id="purchase-date"
            bind:value={purchase.purchaseDate}
            maxValue={today(getLocalTimeZone())}
          />
        </div>
        <FormCurrency
          id="price-currency"
          bind:value={purchase.priceCurrency}
          isPreorder={purchase.purchaseType === 'PREORDER'}
        />
      </div>

      {#if purchase.purchaseType === 'STANDARD'}
        <div class="grid grid-cols-1 gap-4">
          <!-- Price Amount -->
          <FormPrice
            id="price-amount"
            label="{m.add_model_price()} {m.add_model_optional()}"
            bind:value={purchase.priceAmount}
            symbol={regionalManager.getCurrencySymbol(purchase.priceCurrency)}
            placeholder={m.placeholder_amount()}
          />
        </div>
      {:else}
        <PreorderFields
          bind:deposit={purchase.depositAmount}
          total={purchase.preorderTotalAmount}
          currency={purchase.priceCurrency}
          bind:expectedDate={purchase.expectedDate}
        >
          {#snippet totalField()}
            <FormPrice
              id="preorder-total-amount"
              label={m.add_model_preorder_total()}
              bind:value={purchase.preorderTotalAmount}
              symbol={regionalManager.getCurrencySymbol(purchase.priceCurrency)}
              placeholder={m.placeholder_amount()}
            />
          {/snippet}
        </PreorderFields>
      {/if}

      <ConditionFields
        bind:purchaseCondition={purchase.purchaseCondition}
        bind:modelCondition={purchase.modelCondition}
        bind:boxCondition={purchase.boxCondition}
        bind:notes={purchase.notes}
      />
    </div>
  {/if}
</div>
