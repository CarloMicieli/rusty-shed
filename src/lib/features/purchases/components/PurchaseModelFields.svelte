<script lang="ts">
  import type { Category } from '#lib/bindings.ts';
  import { EpochPicker, FormInput, FormPrice, FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { PurchaseItemForm } from '#lib/schemas/purchase-form.ts';
  import { categoryOptions } from '#lib/utils/enum-options.ts';
  import { manufacturerOptions, type ManufacturerChoice } from '#lib/utils/favourite-options.ts';

  interface Props {
    item: PurchaseItemForm;
    /** Starts the ids of the fields */
    id: string;
    symbol: string;
    errorFor: (field: keyof PurchaseItemForm) => string | undefined;
    manufacturers: ManufacturerChoice[];
    disabled: boolean;
    onAddManufacturer: () => void;
  }

  let {
    item = $bindable(),
    id,
    symbol,
    errorFor,
    manufacturers,
    disabled,
    onAddManufacturer
  }: Props = $props();
</script>

<div class="grid grid-cols-1 items-start gap-3 sm:grid-cols-2">
  <FormSelect
    id={`${id}-manufacturer`}
    label={m.purchase_item_manufacturer_label()}
    options={manufacturerOptions(manufacturers)}
    bind:value={item.manufacturerId}
    placeholder={m.purchase_item_manufacturer_placeholder()}
    error={errorFor('manufacturerId')}
    {disabled}
    onQuickAdd={onAddManufacturer}
    quickAddLabel={m.quick_add_drawer_title_manufacturer()}
    isSearchable
    required
  />
  <FormInput
    id={`${id}-product-code`}
    label={m.purchase_item_product_code_label()}
    placeholder={m.purchase_item_product_code_placeholder()}
    bind:value={item.productCode}
    error={errorFor('productCode')}
    {disabled}
    required
  />
  <div class="sm:col-span-2">
    <FormInput
      id={`${id}-description`}
      label={m.purchase_item_description_label()}
      placeholder={m.purchase_item_description_placeholder()}
      bind:value={item.description}
      error={errorFor('description')}
      {disabled}
      required
    />
  </div>
  <FormSelect
    id={`${id}-category`}
    label={m.purchase_item_category_label()}
    options={categoryOptions()}
    bind:value={
      () => item.category, (category) => (item.category = (category ?? '') as Category | '')
    }
    placeholder={m.purchase_item_category_placeholder()}
    error={errorFor('category')}
    {disabled}
    required
  />
  <FormPrice
    id={`${id}-price`}
    label={m.purchase_item_price_label()}
    bind:value={item.price}
    {symbol}
    placeholder={m.placeholder_amount()}
    error={errorFor('price')}
    {disabled}
  />
  <div class="sm:col-span-2">
    <EpochPicker
      label={m.purchase_item_epoch_label()}
      bind:value={item.epoch}
      error={errorFor('epoch')}
      {disabled}
      required
    />
  </div>
</div>
