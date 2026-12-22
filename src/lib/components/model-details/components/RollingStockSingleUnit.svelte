<script lang="ts">
  import type { RollingStock } from '$lib/types/railway-model';
  import type { RailwayModelId } from '$lib/bindings';
  import RollingStockSpecsDrawer from '$lib/features/rolling-stock-edit/components/RollingStockSpecsDrawer.svelte';
  import RollingStockListItemHeader from './RollingStockListItemHeader.svelte';
  import RollingStockUnitSpecsGrid from './RollingStockUnitSpecsGrid.svelte';
  import type {
    InstalledParts,
    RollingStockUnitSpecsFormState
  } from './rolling-stock-unit-specs-form-state';

  interface Props {
    unit: RollingStock;
    installed: InstalledParts;
    editable: boolean;
    formState: RollingStockUnitSpecsFormState | undefined;
    specLoaded: boolean;
    railwayModelId: RailwayModelId;
    onSaveIdentification: (
      field: 'series' | 'roadNumber' | 'livery' | 'depot',
      value: string
    ) => Promise<void>;
    onSaveSpec: (field: string, value: string) => Promise<void>;
    onSaveBoolSpec: (
      field: 'closeCouplers' | 'digitalShunting',
      value: boolean | null
    ) => Promise<void>;
    onSaveLength: (value: string) => Promise<void>;
    onSaveCategory: (category: string) => Promise<void>;
    onSaveSubcategory: (subcategory: string) => Promise<void>;
    onSaveServiceLevel: (serviceLevel: string) => Promise<void>;
    onDelete?: (unitId: string) => Promise<void>;
    deletePending?: boolean;
    onSpecsSaved?: () => Promise<void> | void;
  }

  const {
    unit,
    installed,
    editable,
    formState,
    specLoaded,
    railwayModelId,
    onSaveIdentification,
    onSaveSpec,
    onSaveBoolSpec,
    onSaveLength,
    onSaveCategory,
    onSaveSubcategory,
    onSaveServiceLevel,
    onDelete,
    deletePending = false,
    onSpecsSaved
  }: Props = $props();

  let specsDrawerOpen = $state(false);
</script>

<div class="overflow-hidden rounded-lg border border-border bg-card">
  <div class="border-b border-border bg-card px-3 py-2">
    <RollingStockListItemHeader
      {unit}
      {editable}
      {formState}
      {specLoaded}
      onSaveRoadNumber={(v) => onSaveIdentification('roadNumber', v)}
      {onSaveCategory}
      {onSaveSubcategory}
      onEditSpecs={() => {
        specsDrawerOpen = true;
      }}
      {onDelete}
      {deletePending}
    />
  </div>

  <div class="px-3 pt-3">
    <RollingStockUnitSpecsGrid
      {unit}
      {installed}
      {editable}
      {formState}
      {specLoaded}
      {onSaveIdentification}
      {onSaveSpec}
      {onSaveBoolSpec}
      {onSaveLength}
      {onSaveServiceLevel}
    />
  </div>
</div>

{#if editable}
  <RollingStockSpecsDrawer
    open={specsDrawerOpen}
    {railwayModelId}
    rollingStockId={unit.id}
    ownedRollingStockId={unit.ownedRollingStockId}
    currentCouplerId={unit.currentCouplerId}
    onClose={() => {
      specsDrawerOpen = false;
    }}
    onSaved={() => onSpecsSaved?.()}
  />
{/if}
