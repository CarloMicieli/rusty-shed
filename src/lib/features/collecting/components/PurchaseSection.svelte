<script lang="ts">
  import { getLocalTimeZone, today } from '@internationalized/date';
  import * as m from '#lib/paraglide/messages.js';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ReceiptText from '@lucide/svelte/icons/receipt-text';
  import { Textarea } from '#lib/components/index.ts';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';
  import { FormCurrency, FormPrice, FormSelect } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { todayIsoDate } from '#lib/utils/local-date.ts';
  import { isDepositAboveTotal } from '../schemas/collection-form';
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

  // Purchase conditions
  const purchaseConditionOptions = [
    { value: 'NEW', label: m.collection_item_purchase_condition_new() },
    { value: 'PRE_OWNED', label: m.collection_item_purchase_condition_pre_owned() }
  ];

  // Model conditions
  const modelConditionOptions = [
    { value: 'MINT', label: m.collection_item_condition_mint() },
    { value: 'NEAR_MINT', label: m.collection_item_condition_near_mint() },
    { value: 'EXCELLENT', label: m.collection_item_condition_excellent() },
    { value: 'VERY_GOOD', label: m.collection_item_condition_very_good() },
    { value: 'GOOD', label: m.collection_item_condition_good() },
    { value: 'FAIR', label: m.collection_item_condition_fair() },
    { value: 'POOR', label: m.collection_item_condition_poor() },
    { value: 'FOR_PARTS', label: m.collection_item_condition_for_parts() }
  ];

  // Box conditions
  const boxConditionOptions = [
    { value: 'ORIGINAL_MINT', label: m.purchase_dialog_box_condition_original_mint() },
    { value: 'ORIGINAL_GOOD', label: m.purchase_dialog_box_condition_original_good() },
    { value: 'ORIGINAL_WORN', label: m.purchase_dialog_box_condition_original_worn() },
    { value: 'REPLACEMENT_BOX', label: m.purchase_dialog_box_condition_replacement_box() },
    { value: 'NO_BOX', label: m.purchase_dialog_box_condition_no_box() }
  ];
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

        <!-- Purchase Type toggle -->
        <div>
          <p class={labelClass}>{m.add_model_purchase_type()}</p>
          <div class="flex gap-1 rounded-lg border border-border/60 p-0.5">
            <button
              type="button"
              aria-pressed={purchase.purchaseType === 'STANDARD'}
              class="min-h-11 flex-1 rounded px-2 py-1 text-xs transition-colors sm:min-h-8 {purchase.purchaseType ===
              'STANDARD'
                ? 'bg-primary/15 font-medium text-foreground'
                : 'text-muted-foreground hover:text-foreground'}"
              onclick={() => {
                purchase.purchaseType = 'STANDARD';
                // A hidden field must not stop the form
                if (Number.isNaN(purchase.depositAmount)) purchase.depositAmount = null;
                if (Number.isNaN(purchase.preorderTotalAmount)) purchase.preorderTotalAmount = null;
              }}
            >
              {m.add_model_purchase_type_standard()}
            </button>
            <button
              type="button"
              aria-pressed={purchase.purchaseType === 'PREORDER'}
              class="min-h-11 flex-1 rounded px-2 py-1 text-xs transition-colors sm:min-h-8 {purchase.purchaseType ===
              'PREORDER'
                ? 'bg-primary/15 font-medium text-foreground'
                : 'text-muted-foreground hover:text-foreground'}"
              onclick={() => {
                purchase.purchaseType = 'PREORDER';
                // A hidden field must not stop the form
                if (Number.isNaN(purchase.priceAmount)) purchase.priceAmount = null;
              }}
            >
              {m.add_model_purchase_type_preorder()}
            </button>
          </div>
        </div>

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
        <!-- Preorder fields -->
        <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
          <!-- Deposit Amount -->
          <div>
            <FormPrice
              id="deposit-amount"
              label={m.add_model_deposit_amount()}
              bind:value={purchase.depositAmount}
              symbol={regionalManager.getCurrencySymbol(
                purchase.depositCurrency ?? purchase.priceCurrency
              )}
              placeholder={m.placeholder_amount()}
            />
            {#if isDepositAboveTotal(purchase)}
              <p id="deposit-amount-error" class="mt-1 text-xs text-destructive" role="alert">
                {m.add_model_deposit_above_total()}
              </p>
            {/if}
          </div>

          <!-- Preorder Total Amount -->
          <FormPrice
            id="preorder-total-amount"
            label={m.add_model_preorder_total()}
            bind:value={purchase.preorderTotalAmount}
            symbol={regionalManager.getCurrencySymbol(
              purchase.preorderTotalCurrency ?? purchase.priceCurrency
            )}
            placeholder={m.placeholder_amount()}
          />
        </div>

        <!-- Remaining balance derived display -->
        {#if (purchase.preorderTotalAmount ?? 0) > 0 || (purchase.depositAmount ?? 0) > 0}
          {const remaining = $derived(
            (purchase.preorderTotalAmount || 0) - (purchase.depositAmount || 0)
          )}
          <p class="text-xs text-muted-foreground">
            {m.add_model_remaining_balance()}:
            <span class={remaining < 0 ? 'text-destructive' : 'text-foreground'}>
              {regionalManager.formatCurrencyWith(
                remaining,
                purchase.preorderTotalCurrency ?? purchase.priceCurrency
              )}
            </span>
          </p>
        {/if}

        <!-- Expected Delivery Date -->
        <div>
          <label for="expected-date" class={labelClass}>
            {m.add_model_expected_date()}
            {m.add_model_optional()}
          </label>
          <DatePickerInput id="expected-date" bind:value={purchase.expectedDate} />
        </div>
      {/if}

      <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
        <!-- Purchase Condition -->
        <FormSelect
          id="purchase-condition"
          label="{m.add_model_purchase_condition()} {m.add_model_optional()}"
          options={purchaseConditionOptions}
          bind:value={purchase.purchaseCondition}
          placeholder={m.form_new_model_select_placeholder()}
        />

        <!-- Model Condition -->
        <FormSelect
          id="model-condition"
          label="{m.add_model_model_condition()} {m.add_model_optional()}"
          options={modelConditionOptions}
          bind:value={purchase.modelCondition}
          placeholder={m.form_new_model_select_placeholder()}
        />

        <!-- Box Condition -->
        <FormSelect
          id="box-condition"
          label="{m.add_model_box_condition()} {m.add_model_optional()}"
          options={boxConditionOptions}
          bind:value={purchase.boxCondition}
          placeholder={m.form_new_model_select_placeholder()}
        />
      </div>

      <!-- Notes -->
      <div>
        <label for="notes" class={labelClass}>
          {m.add_model_notes()}
          {m.add_model_optional()}
        </label>
        <Textarea
          id="notes"
          bind:value={purchase.notes}
          rows={3}
          placeholder={m.add_model_notes_placeholder()}
          class="w-full"
        />
      </div>
    </div>
  {/if}
</div>
