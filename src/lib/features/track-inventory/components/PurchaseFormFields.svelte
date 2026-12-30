<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import Plus from '@lucide/svelte/icons/plus';
  import Tag from '@lucide/svelte/icons/tag';
  import Store from '@lucide/svelte/icons/store';
  import type { TrackProductView, SellerView, Currency } from '#lib/bindings.ts';
  import type { Component } from 'svelte';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import { Input, Button } from '#lib/components/index.ts';
  import DatePickerInput from '#lib/components/DatePickerInput.svelte';
  import { FormCurrency, FormPrice } from '#lib/components/drawer/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import { sellerOptions } from '#lib/utils/favourite-options.ts';

  interface Props {
    products?: TrackProductView[];
    sellers?: SellerView[];
    selectedProductId?: string;
    /** Null when there is no number in the field */
    quantity?: number | null;
    priceAmount?: number | null;
    priceCurrency?: Currency;
    selectedSellerId?: string;
    purchaseDate?: string;
    /** The price field is the total paid rather than the price of one piece */
    priceIsTotal?: boolean;
    errors?: Partial<
      Record<'selectedProductId' | 'quantity' | 'priceAmount' | 'purchaseDate', string[]>
    >;
    submitting?: boolean;
    onCreateProduct?: () => void;
  }

  let {
    products = [],
    sellers = [],
    selectedProductId = $bindable(''),
    quantity = $bindable<number | null>(1),
    priceAmount = $bindable(null),
    priceCurrency = $bindable('EUR' as Currency),
    selectedSellerId = $bindable(''),
    purchaseDate = $bindable(today(getLocalTimeZone()).toString()),
    priceIsTotal = false,
    errors = {},
    submitting = false,
    onCreateProduct
  }: Props = $props();

  const totalCents = $derived((priceAmount ?? 0) * (quantity ?? 0));
  const totalDisplay = $derived((totalCents / 100).toFixed(2));
  const currencySymbol = $derived(regionalManager.getCurrencySymbol(priceCurrency));

  const productOptions = $derived(
    products.map((p) => ({
      value: p.track_id,
      label: `${p.manufacturer_name} • ${p.description || p.product_code}`
    }))
  );

  // Auto-focus the quantity input when a product is selected
  $effect(() => {
    if (selectedProductId) {
      // Defer so the DOM has settled after product selection
      setTimeout(() => {
        (document.getElementById('purchase-quantity') as HTMLInputElement | null)?.focus();
      }, 50);
    }
  });
</script>

{#snippet FieldError(id: string, messages: string[] | undefined)}
  {#if messages}
    <p id={`${id}-error`} class="text-xs text-destructive">{messages[0]}</p>
  {/if}
{/snippet}

<div class="space-y-5">
  <!-- ── Track Product (full width) ──────────────────────────────── -->
  <div class="space-y-2">
    <label
      for="track-product-select"
      class="ml-1 text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
    >
      {m.track_purchase_field_product()}
    </label>
    <div class="flex gap-2">
      <div class="flex-1">
        <SearchableSelect
          id="track-product-select"
          options={productOptions}
          bind:value={selectedProductId}
          placeholder={m.track_purchase_field_product_placeholder()}
          addLabel={m.track_purchase_create_product()}
          disabled={submitting}
          aria-invalid={errors.selectedProductId ? 'true' : undefined}
          aria-describedby={errors.selectedProductId ? 'track-product-select-error' : undefined}
        />
      </div>
      <Button
        type="button"
        variant="outline"
        onclick={onCreateProduct}
        class="h-12 w-12 shrink-0 border-border bg-background p-0 text-muted-foreground hover:bg-muted hover:text-foreground"
        disabled={submitting}
        title={m.track_purchase_create_product()}
      >
        <Plus size={20} />
      </Button>
    </div>
    {@render FieldError('track-product-select', errors.selectedProductId)}
  </div>

  <!-- ── Row 1: Quantity + Unit Price ────────────────────────────── -->
  <div class="grid grid-cols-2 gap-4">
    <!-- Quantity -->
    <div class="space-y-2">
      <label
        for="purchase-quantity"
        class="ml-1 text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
      >
        {m.track_purchase_field_quantity()}
      </label>
      <div class="relative">
        <Input
          id="purchase-quantity"
          type="number"
          value={quantity}
          oninput={({ currentTarget: { value } }) =>
            (quantity = value === '' ? null : Number(value))}
          min="1"
          class="h-12 rounded-xl border-border bg-background pl-10 text-foreground focus:border-primary/50 focus:ring-0"
          disabled={submitting}
          required
          aria-invalid={errors.quantity ? 'true' : undefined}
          aria-describedby={errors.quantity ? 'purchase-quantity-error' : undefined}
        />
        <Tag size={16} class="absolute top-1/2 left-4 -translate-y-1/2 text-muted-foreground" />
      </div>
      {@render FieldError('purchase-quantity', errors.quantity)}
    </div>

    <!-- Unit Price -->
    <div class="space-y-2">
      <FormPrice
        label={priceIsTotal
          ? m.track_purchase_field_total_price()
          : m.track_purchase_field_market_price()}
        id="purchase-price"
        bind:value={priceAmount}
        symbol={currencySymbol}
        placeholder={m.placeholder_amount()}
        error={errors.priceAmount?.[0]}
        disabled={submitting}
        required
        inputClass="h-12 rounded-xl border-border bg-background text-foreground focus:border-primary/50 focus:ring-0"
      />
      {#if !priceIsTotal && (quantity ?? 0) > 1 && priceAmount !== null && !Number.isNaN(priceAmount)}
        <p class="ml-1 text-xs text-muted-foreground">
          {m.track_purchase_total()}:
          <span class="font-mono text-foreground">{totalDisplay} {priceCurrency}</span>
        </p>
      {/if}
    </div>
  </div>

  <FormCurrency id="purchase-currency" bind:value={priceCurrency} disabled={submitting} />

  <!-- ── Row 2: Seller (full width) ────────────────────────────────── -->
  <div class="space-y-2">
    <label
      for="purchase-seller"
      class="ml-1 text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
    >
      {m.track_purchase_field_seller()}
    </label>
    <SearchableSelect
      id="purchase-seller"
      options={sellerOptions(sellers)}
      bind:value={selectedSellerId}
      emptyOption={{ value: '', label: m.track_purchase_field_no_seller() }}
      icon={Store as unknown as Component<{
        size?: number | undefined;
        class?: string | undefined;
      }>}
      disabled={submitting}
    />
  </div>

  <!-- ── Row 3: Purchase Date (full width) ─────────────────────── -->
  <div class="space-y-2">
    <label
      for="purchase-date"
      class="ml-1 text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
    >
      {m.track_purchase_field_transaction_date()}
    </label>
    <DatePickerInput
      id="purchase-date"
      bind:value={purchaseDate}
      maxValue={today(getLocalTimeZone())}
      disabled={submitting}
      aria-invalid={errors.purchaseDate ? 'true' : undefined}
      aria-describedby={errors.purchaseDate ? 'purchase-date-error' : undefined}
    />
    {@render FieldError('purchase-date', errors.purchaseDate)}
  </div>
</div>
