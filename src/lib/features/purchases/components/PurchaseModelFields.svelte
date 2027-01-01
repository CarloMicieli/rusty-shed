<script lang="ts">
  import type { Category, CatalogueModelView_Serialize } from '#lib/bindings.ts';
  import { EpochPicker, FormInput, FormPrice, FormSelect } from '#lib/components/drawer/index.ts';
  import type { SelectOption } from '#lib/types/select-option.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { ownScale, type PurchaseItemForm } from '#lib/schemas/purchase-form.ts';
  import { catalogueExtrasFor, type CatalogueModel } from '#lib/utils/catalogue-extras.ts';
  import {
    CatalogueModelLookup,
    StoredModelNotice,
    type StoredModelDetails
  } from '#lib/features/collecting/index.ts';
  import { categoryOptions, powerMethodOptions, scaleOptions } from '#lib/utils/enum-options.ts';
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
    onCatalogueFound: (model: CatalogueModelView_Serialize, catalogue: CatalogueModel) => void;
    /** Fills in the item with a model that is stored already */
    onStoredFound: (details: StoredModelDetails, catalogue: CatalogueModel) => void;
    /** Gives the item back what it had before */
    onStoredForgotten: () => void;
  }

  let {
    item = $bindable(),
    id,
    symbol,
    errorFor,
    manufacturers,
    disabled,
    onAddManufacturer,
    onCatalogueFound,
    onStoredFound,
    onStoredForgotten
  }: Props = $props();

  const stored = $derived(catalogueExtrasFor(item)?.stored);

  const own = $derived.by(() => {
    const values = ownScale(item);
    const labelOf = (options: SelectOption[], value: string) =>
      options.find((option) => option.value === value)?.label ?? value;
    return (
      values && {
        scale: labelOf(scaleOptions(), values.scale),
        powerMethod: labelOf(powerMethodOptions(), values.powerMethod)
      }
    );
  });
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
  <div class="space-y-1 sm:col-span-2">
    <StoredModelNotice
      manufacturerId={item.manufacturerId}
      productCode={item.productCode}
      catalogue={item.catalogue}
      onFound={onStoredFound}
      onForgotten={onStoredForgotten}
    >
      <CatalogueModelLookup
        manufacturerId={item.manufacturerId}
        productCode={item.productCode}
        catalogue={item.catalogue}
        hasDetails={!!item.description.trim() || !!item.category || !!item.epoch}
        {disabled}
        warnsWithoutVehicles
        onFound={onCatalogueFound}
      />
    </StoredModelNotice>
    {#if own}
      <p class="text-xs text-muted-foreground">{m.purchase_item_own_scale(own)}</p>
    {/if}
  </div>
  <div class="sm:col-span-2">
    <FormInput
      id={`${id}-description`}
      label={m.purchase_item_description_label()}
      placeholder={m.purchase_item_description_placeholder()}
      bind:value={item.description}
      error={errorFor('description')}
      disabled={disabled || (!!stored && !stored.lacksDescription)}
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
    disabled={disabled || !!stored}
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
      disabled={disabled || !!stored}
      required
    />
  </div>
</div>
