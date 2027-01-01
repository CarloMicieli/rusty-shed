<script lang="ts">
  import type { SelectOption } from '#lib/types/select-option.ts';
  import { FormInput, FormPrice, FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    hasQuantity,
    needsInventory,
    type PurchaseItemForm
  } from '#lib/schemas/purchase-form.ts';

  interface Props {
    item: PurchaseItemForm;
    /** Starts the ids of the fields */
    id: string;
    symbol: string;
    errorFor: (field: keyof PurchaseItemForm) => string | undefined;
    products: SelectOption[];
    inventories: SelectOption[];
    disabled: boolean;
    /** Missing for the products that cannot be created here */
    onAddProduct?: () => void;
    onAddInventory: () => void;
  }

  let {
    item = $bindable(),
    id,
    symbol,
    errorFor,
    products,
    inventories,
    disabled,
    onAddProduct,
    onAddInventory
  }: Props = $props();

  const isSparePart = $derived(item.kind === 'SPARE_PART');
  const priceLabel = $derived.by(() => {
    if (isSparePart) return m.spare_parts_package_price();
    return item.kind === 'PUBLICATION'
      ? m.purchase_item_price_label()
      : m.track_purchase_field_market_price();
  });
</script>

<div class="grid grid-cols-1 items-start gap-3 sm:grid-cols-2">
  <div class="sm:col-span-2">
    <FormSelect
      id={`${id}-product`}
      label={m.scenery_product()}
      options={products}
      bind:value={item.productId}
      placeholder={m.scenery_product_placeholder()}
      error={errorFor('productId')}
      {disabled}
      onQuickAdd={onAddProduct}
      quickAddLabel={m.scenery_product_create()}
      isSearchable
      required
    />
  </div>
  {#if needsInventory(item.kind) && inventories.length > 1}
    <div class="sm:col-span-2">
      <FormSelect
        id={`${id}-inventory`}
        label={m.purchase_inventory_label()}
        options={inventories}
        bind:value={item.inventoryId}
        placeholder={m.purchase_inventory_placeholder()}
        error={errorFor('inventoryId')}
        {disabled}
        onQuickAdd={onAddInventory}
        quickAddLabel={m.purchase_inventory_create()}
        required
      />
    </div>
  {/if}
  {#if hasQuantity(item.kind)}
    <FormInput
      id={`${id}-quantity`}
      type="number"
      min="1"
      label={isSparePart ? m.spare_parts_packages() : m.track_purchase_field_quantity()}
      bind:value={item.quantity}
      error={errorFor('quantity')}
      {disabled}
      required
    />
  {/if}
  <FormPrice
    id={`${id}-price`}
    label={priceLabel}
    bind:value={item.price}
    {symbol}
    placeholder={m.placeholder_amount()}
    error={errorFor('price')}
    {disabled}
    required
  />
</div>
