<script lang="ts">
  /** The fields shared by the purchases of tracks, scenery, spare parts and decoders */
  import { getLocalTimeZone, today } from '@internationalized/date';
  import { Portal } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import type { Currency } from '#lib/bindings.ts';
  import { DatePickerInput } from '#lib/components/index.ts';
  import { FormCurrency, FormInput, FormPrice, FormSelect } from '#lib/components/drawer/index.ts';
  import {
    QuickAddDrawer,
    SellerSelect,
    type QuickAddEntity
  } from '#lib/features/quick-add/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import type { SelectOption } from '#lib/types/select-option.ts';
  import { totalPriceOf, type PaidTotal } from '#lib/utils/unit-price.ts';

  interface Props {
    /** Start of the id of each field */
    id: string;
    products: SelectOption[];
    sellers: { id: string; name: string; isFavourite?: boolean }[];
    productId: string;
    /** Null when there is no number in the field */
    quantity: number | null;
    /** Minor units, for each unit */
    unitPrice: number | null;
    currency: Currency;
    /** Empty when it is not known */
    sellerId: string;
    purchaseDate: string;
    /** What was paid for the purchase being edited, when only its total is stored */
    paid?: PaidTotal | null;
    productLabel?: string;
    productPlaceholder?: string;
    /** Missing when the product can't be changed */
    onAddProduct?: () => void;
    addProductLabel?: string;
    /** Shown below the product */
    productActions?: Snippet;
    quantityLabel?: string;
    priceLabel?: string;
    /** Takes the place of the total */
    summary?: string | null;
    errors?: Partial<
      Record<'productId' | 'quantity' | 'unitPrice' | 'purchaseDate', string | undefined>
    >;
    disabled?: boolean;
  }

  let {
    id,
    products,
    sellers,
    productId = $bindable(),
    quantity = $bindable(),
    unitPrice = $bindable(),
    currency = $bindable(),
    sellerId = $bindable(),
    purchaseDate = $bindable(),
    paid = null,
    productLabel = m.scenery_product(),
    productPlaceholder = m.scenery_product_placeholder(),
    onAddProduct,
    addProductLabel,
    productActions,
    quantityLabel = m.track_purchase_field_quantity(),
    priceLabel = m.track_purchase_field_market_price(),
    summary,
    errors = {},
    disabled = false
  }: Props = $props();

  let isAddingSeller = $state(false);
  let addedSellers = $state.raw<QuickAddEntity[]>([]);

  const allSellers = $derived([...sellers, ...addedSellers]);
  const total = $derived(
    quantity && quantity > 1 && unitPrice
      ? `${m.track_purchase_total()}: ${regionalManager.formatCurrencyWith(
          totalPriceOf(unitPrice, quantity, paid),
          currency
        )}`
      : null
  );

  function handleSellerAdded(seller: QuickAddEntity) {
    addedSellers = [...addedSellers, seller];
    sellerId = seller.id;
    isAddingSeller = false;
  }
</script>

<div>
  <FormSelect
    id="{id}-product"
    label={productLabel}
    options={products}
    bind:value={productId}
    placeholder={productPlaceholder}
    error={errors.productId}
    disabled={disabled || !onAddProduct}
    onQuickAdd={onAddProduct}
    quickAddLabel={addProductLabel}
    isSearchable
    required
  />
  {@render productActions?.()}
</div>
<div>
  <div class="grid grid-cols-2 gap-4">
    <FormInput
      id="{id}-quantity"
      type="number"
      min="1"
      label={quantityLabel}
      bind:value={quantity}
      error={errors.quantity}
      {disabled}
      required
    />
    <FormPrice
      id="{id}-price"
      label={priceLabel}
      bind:value={unitPrice}
      symbol={regionalManager.getCurrencySymbol(currency)}
      placeholder={m.placeholder_amount()}
      error={errors.unitPrice}
      {disabled}
      required
    />
  </div>
  <!-- Always takes its space: it appears when the price loses the focus, and would otherwise
         move the field being clicked -->
  <p class="mt-2 min-h-5 text-sm text-muted-foreground tabular-nums" aria-live="polite">
    {summary === undefined ? total : summary}
  </p>
</div>
<FormCurrency id="{id}-currency" bind:value={currency} {disabled} />
<SellerSelect
  id="{id}-seller"
  sellers={allSellers}
  bind:value={() => sellerId, (value) => (sellerId = value ?? '')}
  {disabled}
  onQuickAdd={() => (isAddingSeller = true)}
/>
<div class="space-y-1">
  <label for="{id}-date" class="text-[10px] font-bold text-muted-foreground uppercase">
    {m.track_purchase_field_transaction_date()} *
  </label>
  <DatePickerInput
    id="{id}-date"
    bind:value={purchaseDate}
    maxValue={today(getLocalTimeZone())}
    {disabled}
    aria-invalid={errors.purchaseDate ? 'true' : undefined}
    aria-describedby={errors.purchaseDate ? `${id}-date-error` : undefined}
  />
  {#if errors.purchaseDate}
    <p id="{id}-date-error" class="text-xs text-destructive">{errors.purchaseDate}</p>
  {/if}
</div>

{#if isAddingSeller}
  <!-- Out of the drawer and of its form, which it would otherwise be a part of -->
  <Portal>
    <QuickAddDrawer
      target="seller"
      existingNames={allSellers.map(({ name }) => name)}
      onSuccess={handleSellerAdded}
      onClose={() => (isAddingSeller = false)}
    />
  </Portal>
{/if}
