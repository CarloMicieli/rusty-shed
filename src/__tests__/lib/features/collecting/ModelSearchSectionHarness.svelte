<script lang="ts">
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import ModelSearchSection from '#lib/features/collecting/components/ModelSearchSection.svelte';
  import type { Manufacturer, SellerView } from '#lib/bindings.ts';
  import type { AddModelFormState } from '#lib/features/collecting/types/AddModelFormTypes.ts';

  let {
    form = $bindable(),
    manufacturers = [],
    sellers = [],
    showPurchaseSection = $bindable(false),
    isRollingStockExpanded = $bindable(false),
    validationErrors = {},
    isLoading = false,
    onAddRollingStock = () => {},
    onRemoveRollingStock = () => {},
    onTogglePurchaseSection = () => {}
  }: {
    form: AddModelFormState;
    manufacturers?: Manufacturer[];
    sellers?: SellerView[];
    showPurchaseSection?: boolean;
    isRollingStockExpanded?: boolean;
    validationErrors?: Record<string, unknown>;
    isLoading?: boolean;
    onAddRollingStock?: () => void;
    onRemoveRollingStock?: (uid: string) => void;
    onTogglePurchaseSection?: () => void;
  } = $props();
</script>

<Tooltip.Provider>
  <ModelSearchSection
    onCreateManufacturer={() => Promise.resolve({ ok: false, message: '' })}
    bind:form
    {manufacturers}
    {sellers}
    bind:showPurchaseSection
    bind:isRollingStockExpanded
    {validationErrors}
    {isLoading}
    {onAddRollingStock}
    {onRemoveRollingStock}
    {onTogglePurchaseSection}
  />
</Tooltip.Provider>
