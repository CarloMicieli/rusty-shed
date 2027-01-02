<script lang="ts">
  import type { CreateManufacturer } from '#lib/utils/favourite-options.ts';
  import type { CatalogueModelView_Serialize, Manufacturer, SellerView } from '#lib/bindings.ts';
  import type { AddModelFormState } from '#lib/features/collecting/types/AddModelFormTypes.ts';
  import * as m from '#lib/paraglide/messages.js';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Plus from '@lucide/svelte/icons/plus';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { Collapsible as CollapsiblePrimitive } from 'bits-ui';
  import { Button } from '#lib/components/index.ts';
  import ModelInfoSection from '#lib/components/drawer/sections/ModelInfoSection.svelte';
  import { catalogueExtrasFor, type CatalogueModel } from '#lib/utils/catalogue-extras.ts';
  import type { StoredModelDetails } from '../utils/storedModel';
  import CatalogueLookup from './CatalogueLookup.svelte';
  import StoredModelNotice from './StoredModelNotice.svelte';
  import RollingStockEntry from './RollingStockEntry.svelte';
  import PurchaseSection from './PurchaseSection.svelte';

  interface ValidationErrors {
    manufacturerId?: string;
    productCode?: string;
    description?: string;
    category?: string;
    scale?: string;
    powerMethod?: string;
    epoch?: string;
    rollingStocks?: string;
    rollingStockErrors?: Array<{
      prototypeId?: string;
      category?: string;
      type?: string;
    }>;
  }

  interface Props {
    /** Full form state, bound two-way */
    form: AddModelFormState;
    /** Reference data for dropdowns */
    manufacturers: Manufacturer[];
    sellers: SellerView[];
    /** Whether the purchase section is expanded */
    showPurchaseSection: boolean;
    /** Whether the rolling stock section is expanded */
    isRollingStockExpanded: boolean;
    /** Validation errors to display */
    validationErrors: ValidationErrors;
    /** Whether reference data is still loading */
    isLoading?: boolean;
    /** Callbacks */
    onAddRollingStock: () => void;
    onRemoveRollingStock: (uid: string) => void;
    onDuplicateRollingStock?: (uid: string) => void;
    onTogglePurchaseSection: () => void;
    onQuickAddManufacturer?: () => void;
    onCreateManufacturer: CreateManufacturer;
    onQuickAddSeller?: () => void;
    /** Applies a model of the catalogue to the form; false when the user keeps their own details */
    onCatalogueModelFound?: (model: CatalogueModelView_Serialize) => boolean;
    /** Fills in the form with a model that is stored already */
    onStoredModelFound?: (details: StoredModelDetails, catalogue: CatalogueModel) => void;
    /** Gives the form back what it had before */
    onStoredModelForgotten?: () => void;
  }

  let {
    form = $bindable(),
    manufacturers,
    sellers,
    showPurchaseSection = $bindable(),
    isRollingStockExpanded = $bindable(),
    validationErrors,
    isLoading = false,
    onAddRollingStock,
    onRemoveRollingStock,
    onDuplicateRollingStock,
    onTogglePurchaseSection,
    onQuickAddManufacturer,
    onCreateManufacturer,
    onQuickAddSeller,
    onCatalogueModelFound,
    onStoredModelFound,
    onStoredModelForgotten
  }: Props = $props();

  const stored = $derived(catalogueExtrasFor(form)?.stored);
  const rollingStockCountLabel = $derived(m.add_model_rolling_stock_items_label());
</script>

<!-- Model Info Section (shared drawer component) -->
<ModelInfoSection
  bind:manufacturerId={() => form.manufacturerId, (value) => (form.manufacturerId = value)}
  bind:productCode={() => form.productCode, (value) => (form.productCode = value)}
  bind:description={() => form.description, (value) => (form.description = value)}
  bind:category={() => form.category, (value) => (form.category = value)}
  bind:scale={() => form.scale, (value) => (form.scale = value)}
  bind:powerMethod={() => form.powerMethod, (value) => (form.powerMethod = value)}
  bind:epoch={() => form.epoch, (value) => (form.epoch = value)}
  {manufacturers}
  {isLoading}
  {onQuickAddManufacturer}
  {onCreateManufacturer}
  errors={validationErrors}
  {stored}
>
  {#snippet lookup()}
    {#snippet onlineLookup()}
      {#if onCatalogueModelFound}
        <CatalogueLookup
          manufacturerId={form.manufacturerId}
          productCode={form.productCode}
          onFound={onCatalogueModelFound}
        />
      {/if}
    {/snippet}
    {#if onStoredModelFound && onStoredModelForgotten}
      <StoredModelNotice
        manufacturerId={form.manufacturerId}
        productCode={form.productCode}
        catalogue={form.catalogue}
        onFound={onStoredModelFound}
        onForgotten={onStoredModelForgotten}
        children={onlineLookup}
      />
    {:else}
      {@render onlineLookup()}
    {/if}
  {/snippet}
</ModelInfoSection>

<!-- Rolling Stocks Section. The vehicles of a stored model are changed on its page. -->
{#if !stored?.vehicleCount}
  <CollapsiblePrimitive.Root bind:open={isRollingStockExpanded}>
    <div class="overflow-hidden rounded-lg border border-border bg-card">
      <CollapsiblePrimitive.Trigger
        type="button"
        class="flex min-h-11 w-full items-center justify-between px-4 py-3 text-left transition-all duration-300 hover:bg-muted"
      >
        <div class="flex items-center gap-3">
          <TrainFront size={14} class="text-muted-foreground" />
          <p class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase">
            {m.add_model_section_rolling_stock()}
          </p>
          <span class="font-mono text-[10px] text-muted-foreground uppercase">
            ({form.rollingStocks.length}) {rollingStockCountLabel}
          </span>
        </div>
        <ChevronDown
          size={16}
          class={`text-muted-foreground transition-transform duration-300 ${isRollingStockExpanded ? 'rotate-180' : ''}`}
        />
      </CollapsiblePrimitive.Trigger>
      {#if form.rollingStocks.length === 0}
        <p class="px-4 pb-3 text-xs text-muted-foreground">{m.add_model_no_vehicles_hint()}</p>
      {/if}

      <CollapsiblePrimitive.Content
        class="border-t border-border px-4 py-4 transition-all duration-300"
      >
        {#if form.rollingStocks.length > 0}
          <div class="mb-4 flex items-center justify-end">
            <Button
              type="button"
              variant="ghost"
              size="sm"
              class="border border-layout-border bg-transparent text-foreground hover:bg-primary/15"
              onclick={onAddRollingStock}
            >
              <Plus size={16} />
              <span>{m.add_model_add_rolling_stock()}</span>
            </Button>
          </div>
        {/if}

        {#if validationErrors.rollingStocks}
          <p class="mb-3 text-sm text-destructive">{validationErrors.rollingStocks}</p>
        {/if}

        {#if form.rollingStocks.length === 0}
          <div
            class="flex min-h-[160px] flex-col items-center justify-center rounded-lg border-2 border-dashed border-border bg-background px-6 py-6 text-center"
          >
            <TrainFront size={44} class="mb-3 text-muted-foreground opacity-40" />
            <p class="text-sm font-medium text-foreground">
              {m.add_model_empty_rolling_stocks_title()}
            </p>
            <p class="mt-1 max-w-sm text-xs text-muted-foreground">
              {m.add_model_empty_rolling_stocks_subtitle()}
            </p>

            <Button
              type="button"
              variant="ghost"
              class="mt-4 border border-primary bg-background/50 text-primary hover:bg-primary/10"
              onclick={onAddRollingStock}
            >
              <Plus size={16} />
              <span>{m.add_model_add_first_rolling_stock()}</span>
            </Button>
          </div>
        {:else}
          <div class="space-y-4">
            {#each form.rollingStocks as entry, index (entry.uid)}
              <RollingStockEntry
                bind:entry={form.rollingStocks[index]}
                canRemove={true}
                onRemove={() => onRemoveRollingStock(entry.uid)}
                onDuplicate={onDuplicateRollingStock && (() => onDuplicateRollingStock(entry.uid))}
                errors={validationErrors.rollingStockErrors?.[index]}
              />
            {/each}
          </div>
        {/if}
      </CollapsiblePrimitive.Content>
    </div>
  </CollapsiblePrimitive.Root>
{/if}

<!-- Purchase Section -->
<PurchaseSection
  bind:purchase={() => form.purchase, (value) => (form.purchase = value)}
  {sellers}
  bind:expanded={showPurchaseSection}
  onToggle={onTogglePurchaseSection}
  {onQuickAddSeller}
/>
