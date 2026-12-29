<script lang="ts">
  import { getLocalTimeZone, today } from '@internationalized/date';
  import type { PowerMethod, Scale } from '#lib/bindings.ts';
  import { DatePickerInput } from '#lib/components/index.ts';
  import { FormCurrency, FormSelect } from '#lib/components/drawer/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { PurchaseErrors, PurchaseForm } from '#lib/schemas/purchase-form.ts';
  import { powerMethodOptions, scaleOptions } from '#lib/utils/enum-options.ts';
  import { sellerOptions } from '#lib/utils/favourite-options.ts';

  interface Props {
    values: PurchaseForm;
    errors: PurchaseErrors;
    sellers: { id: string; name: string }[];
    disabled: boolean;
    onAddSeller: () => void;
  }

  let { values = $bindable(), errors, sellers, disabled, onAddSeller }: Props = $props();

  const hasModels = $derived(values.items.some(({ kind }) => kind === 'RAILWAY_MODEL'));
</script>

<div class="grid grid-cols-2 gap-3 px-4 py-3 sm:gap-4">
  <FormSelect
    id="purchase-seller"
    label={m.purchase_seller_label()}
    options={sellerOptions(sellers)}
    bind:value={values.sellerId}
    emptyOption={{ value: '', label: m.track_purchase_field_no_seller() }}
    error={errors.sellerId}
    {disabled}
    onQuickAdd={onAddSeller}
    quickAddLabel={m.quick_add_drawer_title_seller()}
    isSearchable
  />
  <div class="min-w-0 space-y-1">
    <label for="purchase-date" class="text-[10px] font-bold text-muted-foreground uppercase">
      {m.purchase_date_label()} *
    </label>
    <DatePickerInput
      id="purchase-date"
      bind:value={values.purchaseDate}
      maxValue={today(getLocalTimeZone())}
      {disabled}
      aria-invalid={errors.purchaseDate ? 'true' : undefined}
      aria-describedby={errors.purchaseDate ? 'purchase-date-error' : undefined}
    />
    {#if errors.purchaseDate}
      <p id="purchase-date-error" class="text-xs text-destructive">{errors.purchaseDate}</p>
    {/if}
  </div>
  <div class="col-span-2">
    <FormCurrency id="purchase-currency" bind:value={values.currency} {disabled} />
  </div>
  {#if hasModels}
    <FormSelect
      id="purchase-scale"
      label={m.purchase_scale_label()}
      options={scaleOptions()}
      bind:value={() => values.scale, (scale) => (values.scale = (scale ?? '') as Scale | '')}
      error={errors.scale}
      {disabled}
      required
    />
    <FormSelect
      id="purchase-power-method"
      label={m.purchase_power_label()}
      options={powerMethodOptions()}
      bind:value={
        () => values.powerMethod,
        (method) => (values.powerMethod = (method ?? '') as PowerMethod | '')
      }
      error={errors.powerMethod}
      {disabled}
      required
    />
  {/if}
</div>
