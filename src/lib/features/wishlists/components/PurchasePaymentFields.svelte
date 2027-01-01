<script lang="ts">
  import { FormCurrency } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { CurrencyInput } from '#lib/components/index.ts';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { CalendarDate } from '@internationalized/date';
  import type { Currency, SellerView } from '#lib/bindings.ts';
  import { ConditionFields } from '#lib/features/collecting/index.ts';
  import { SellerSelect } from '#lib/features/quick-add/index.ts';

  interface Props {
    priceAmount: number | null;
    priceCurrency: Currency;
    purchaseDate: string;
    selectedSellerId: string;
    selectedPurchaseCondition: string | null;
    selectedModelCondition: string | null;
    selectedBoxCondition: string | null;
    notes: string;
    sellers: SellerView[];
    /** Shown when the sellers could not be loaded */
    sellersError?: string;
    priceError?: string;
    dateError?: string;
    isSubmitting: boolean;
    today: string;
  }

  let {
    priceAmount = $bindable(),
    priceCurrency = $bindable(),
    purchaseDate = $bindable(),
    selectedSellerId = $bindable(),
    selectedPurchaseCondition = $bindable(),
    selectedModelCondition = $bindable(),
    selectedBoxCondition = $bindable(),
    notes = $bindable(),
    sellers,
    sellersError,
    priceError,
    dateError,
    isSubmitting,
    today
  }: Props = $props();

  const todayCalendar = $derived.by(() => {
    const [y, mo, d] = today.split('-').map(Number);
    return new CalendarDate(y, mo, d);
  });
</script>

<!-- Price -->
<div class="space-y-2">
  <label
    for="purchase-price"
    class="text-[10px] font-bold tracking-widest text-muted-foreground uppercase"
  >
    {m.purchase_dialog_price_label()}
    {m.add_model_optional()}
  </label>
  <div class="flex gap-2">
    <CurrencyInput
      id="purchase-price"
      bind:value={priceAmount}
      symbol={regionalManager.getCurrencySymbol(priceCurrency)}
      placeholder={m.purchase_dialog_price_placeholder()}
      disabled={isSubmitting}
      class="flex-1"
      label={m.purchase_dialog_price_label()}
      aria-invalid={priceError ? 'true' : undefined}
      aria-describedby={priceError ? 'purchase-price-error' : undefined}
    />
  </div>
  {#if priceError}
    <p id="purchase-price-error" class="text-xs text-destructive">{priceError}</p>
  {/if}
</div>

<FormCurrency id="purchase-currency" bind:value={priceCurrency} disabled={isSubmitting} />

<!-- Purchase Date -->
<div class="space-y-2">
  <label for="purchase-date" class="text-xs tracking-wider text-muted-foreground uppercase">
    {m.purchase_dialog_date_label()}
  </label>
  <DatePickerInput
    id="purchase-date"
    bind:value={purchaseDate}
    maxValue={todayCalendar}
    disabled={isSubmitting}
    aria-invalid={dateError ? 'true' : undefined}
    aria-describedby={dateError ? 'purchase-date-error' : undefined}
  />
  {#if dateError}
    <p id="purchase-date-error" class="text-xs text-destructive">{dateError}</p>
  {/if}
</div>

<!-- Seller (optional) -->
<SellerSelect
  id="purchase-seller"
  {sellers}
  bind:value={selectedSellerId}
  error={sellersError}
  disabled={isSubmitting}
/>

<ConditionFields
  bind:purchaseCondition={selectedPurchaseCondition}
  bind:modelCondition={selectedModelCondition}
  bind:boxCondition={selectedBoxCondition}
  bind:notes
  disabled={isSubmitting}
/>
