<script lang="ts">
  import { getLocalTimeZone, today } from '@internationalized/date';
  import * as m from '#lib/paraglide/messages.js';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ReceiptText from '@lucide/svelte/icons/receipt-text';
  import { Textarea, CurrencyInput } from '#lib/components/index.ts';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';
  import { FormCurrency, FormSelect } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import { isDepositAboveTotal } from '#lib/schemas/collection-form.ts';
  import type { SellerView } from '#lib/bindings.ts';
  import type { PurchaseFormState } from '#lib/features/collection/types/AddModelFormTypes.ts';

  interface Props {
    /** Purchase state bound two-way */
    purchase: PurchaseFormState;
    /** Available sellers for dropdown */
    sellers: SellerView[];
    /** Whether section is expanded */
    expanded: boolean;
    /** Toggle expanded state */
    onToggle: () => void;
    /** Enable mechanical dark mode styling */
    dark?: boolean;
    /** Optional quick-add callback for the seller select */
    onQuickAddSeller?: () => void;
  }

  let {
    purchase = $bindable(),
    sellers,
    expanded = $bindable(),
    onToggle,
    dark = false,
    onQuickAddSeller
  }: Props = $props();

  const darkTextarea =
    'w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus:border-primary/60 focus:ring-2 focus:ring-primary/30 focus:outline-none resize-none';

  const darkCurrencyInputClass =
    'border-border bg-background text-foreground placeholder:text-muted-foreground focus:border-primary/60 focus:ring-primary/30';

  // Map sellers to FormSelect option shape
  const sellerOptions = $derived(sellers.map((s) => ({ value: s.id, label: s.name })));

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

<div
  class={`purchase-section overflow-hidden rounded-lg border ${
    dark ? 'border-layout-border bg-zinc-950/90' : 'border-border bg-card text-card-foreground'
  }`}
>
  <!-- Section Header -->
  <button
    type="button"
    class={`flex w-full items-center justify-between px-4 py-3 text-left text-foreground transition-all duration-300 ${
      dark ? 'hover:bg-zinc-900' : 'hover:bg-muted'
    }`}
    onclick={onToggle}
    aria-expanded={expanded}
  >
    <div class="flex items-center gap-3">
      <ReceiptText size={14} class="text-muted-foreground" />
      {#if dark}
        <p class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase">
          {m.add_model_section_purchase()}
        </p>
      {:else}
        <h3 class="text-lg font-semibold">{m.add_model_section_purchase()}</h3>
      {/if}
    </div>
    <ChevronDown
      size={16}
      class={`text-muted-foreground transition-transform duration-300 ${expanded ? 'rotate-180' : ''}`}
    />
  </button>

  <!-- Section Content -->
  {#if expanded}
    <div
      class={[
        'space-y-4 border-t bg-zinc-900/60 px-4 py-4 transition-all duration-300',
        dark ? 'border-layout-border' : 'border-border'
      ]}
    >
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <!-- Seller -->
        <FormSelect
          id="seller"
          label="{m.add_model_seller()} {m.add_model_optional()}"
          options={sellerOptions}
          bind:value={purchase.sellerId}
          placeholder="-- {m.add_model_seller()} --"
          onQuickAdd={onQuickAddSeller}
          quickAddLabel={m.quick_add_drawer_title_seller()}
        />

        <!-- Purchase Type toggle -->
        <div>
          <div class="mb-1 block">
            {#if dark}
              <span class="text-[10px] text-muted-foreground uppercase">
                {m.add_model_purchase_type()}
              </span>
            {:else}
              <span class="text-sm text-muted-foreground">{m.add_model_purchase_type()}</span>
            {/if}
          </div>
          <div class="flex gap-1 rounded-lg border border-border/60 p-0.5">
            <button
              type="button"
              class="flex-1 rounded px-2 py-1 text-xs transition-colors {purchase.purchaseType ===
              'STANDARD'
                ? 'bg-primary/15 font-medium text-primary'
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
              class="flex-1 rounded px-2 py-1 text-xs transition-colors {purchase.purchaseType ===
              'PREORDER'
                ? 'bg-primary/15 font-medium text-primary'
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
          <label
            for="purchase-date"
            class="mb-1 block text-xs tracking-wider text-muted-foreground uppercase"
          >
            {purchase.purchaseType === 'PREORDER'
              ? m.add_model_preorder_date()
              : m.add_model_purchase_date()}
            <span class="ml-1 opacity-50">{m.add_model_optional()}</span>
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
          <div>
            <label for="price-amount" class="mb-1 block">
              {#if dark}
                <span class="text-[10px] text-muted-foreground uppercase">
                  {m.add_model_price()}
                </span>
                <span class="ml-1 text-muted-foreground/50">{m.add_model_optional()}</span>
              {:else}
                <span class="text-sm text-muted-foreground">{m.add_model_price()}</span>
                <span class="ml-1 text-xs text-muted-foreground/60">{m.add_model_optional()}</span>
              {/if}
            </label>
            <CurrencyInput
              id="price-amount"
              bind:value={purchase.priceAmount}
              symbol={regionalManager.getCurrencySymbol(purchase.priceCurrency)}
              placeholder={m.placeholder_amount()}
              class="w-full"
              label={m.add_model_price()}
              inputClass={dark ? darkCurrencyInputClass : ''}
            />
          </div>
        </div>
      {:else}
        <!-- Preorder fields -->
        <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
          <!-- Deposit Amount -->
          <div>
            <label for="deposit-amount" class="mb-1 block">
              {#if dark}
                <span class="text-[10px] text-muted-foreground uppercase">
                  {m.add_model_deposit_amount()}
                </span>
              {:else}
                <span class="text-sm text-muted-foreground">{m.add_model_deposit_amount()}</span>
              {/if}
            </label>
            <CurrencyInput
              id="deposit-amount"
              bind:value={purchase.depositAmount}
              symbol={regionalManager.getCurrencySymbol(
                purchase.depositCurrency ?? purchase.priceCurrency
              )}
              placeholder={m.placeholder_amount()}
              class="w-full"
              label={m.add_model_deposit_amount()}
              inputClass={dark ? darkCurrencyInputClass : ''}
            />
            {#if isDepositAboveTotal(purchase)}
              <p id="deposit-amount-error" class="mt-1 text-xs text-destructive" role="alert">
                {m.add_model_deposit_above_total()}
              </p>
            {/if}
          </div>

          <!-- Preorder Total Amount -->
          <div>
            <label for="preorder-total-amount" class="mb-1 block">
              {#if dark}
                <span class="text-[10px] text-muted-foreground uppercase">
                  {m.add_model_preorder_total()}
                </span>
              {:else}
                <span class="text-sm text-muted-foreground">{m.add_model_preorder_total()}</span>
              {/if}
            </label>
            <CurrencyInput
              id="preorder-total-amount"
              bind:value={purchase.preorderTotalAmount}
              symbol={regionalManager.getCurrencySymbol(
                purchase.preorderTotalCurrency ?? purchase.priceCurrency
              )}
              placeholder={m.placeholder_amount()}
              class="w-full"
              label={m.add_model_preorder_total()}
              inputClass={dark ? darkCurrencyInputClass : ''}
            />
          </div>
        </div>

        <!-- Remaining balance derived display -->
        {#if (purchase.preorderTotalAmount ?? 0) > 0 || (purchase.depositAmount ?? 0) > 0}
          {const remaining = $derived(
            (purchase.preorderTotalAmount || 0) - (purchase.depositAmount || 0)
          )}
          <p class="text-xs text-muted-foreground">
            {m.add_model_remaining_balance()}:
            <span class={remaining < 0 ? 'text-destructive' : 'text-primary'}>
              {regionalManager.formatCurrencyWith(
                remaining,
                purchase.preorderTotalCurrency ?? purchase.priceCurrency
              )}
            </span>
          </p>
        {/if}

        <!-- Expected Delivery Date -->
        <div>
          <label
            for="expected-date"
            class="mb-1 block text-xs tracking-wider text-muted-foreground uppercase"
          >
            {m.add_model_expected_date()}
            <span class="ml-1 opacity-50">{m.add_model_optional()}</span>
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
        <label for="notes" class="mb-1 block">
          {#if dark}
            <span class="text-[10px] text-muted-foreground uppercase">{m.add_model_notes()}</span>
            <span class="ml-1 text-muted-foreground/50">{m.add_model_optional()}</span>
          {:else}
            <span class="text-sm text-muted-foreground">{m.add_model_notes()}</span>
            <span class="ml-1 text-xs text-muted-foreground/60">{m.add_model_optional()}</span>
          {/if}
        </label>
        {#if dark}
          <textarea
            id="notes"
            bind:value={purchase.notes}
            rows={3}
            placeholder={m.add_model_notes_placeholder()}
            class={darkTextarea}></textarea>
        {:else}
          <Textarea
            id="notes"
            bind:value={purchase.notes}
            rows={3}
            placeholder={m.add_model_notes_placeholder()}
            class="w-full"
          />
        {/if}
      </div>
    </div>
  {/if}
</div>
