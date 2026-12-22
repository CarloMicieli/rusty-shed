<script lang="ts">
  import type { RollingStock } from '$lib/types/railway-model';
  import type { RailwayModelId } from '$lib/bindings';
  import { Accordion as AccordionPrimitive } from 'bits-ui';
  import * as Accordion from '$lib/components/ui/accordion';
  import RollingStockSpecsDrawer from '$lib/features/rolling-stock-edit/components/RollingStockSpecsDrawer.svelte';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import * as m from '$lib/paraglide/messages';
  import { getServiceLevelOptions } from './constants';
  import { sharedLivery } from './rolling-stock-summary';
  import RollingStockListItemHeader from './RollingStockListItemHeader.svelte';
  import RollingStockUnitSpecsGrid from './RollingStockUnitSpecsGrid.svelte';
  import type {
    InstalledParts,
    RollingStockUnitSpecsFormState
  } from './rolling-stock-unit-specs-form-state';

  interface Props {
    units: RollingStock[];
    /** Ids of the units showing their details */
    expanded?: string[];
    installedParts: (unit: RollingStock) => InstalledParts;
    editable: boolean;
    railwayModelId: RailwayModelId;
    rollingStockFormState: Map<string, RollingStockUnitSpecsFormState>;
    rollingStockSpecLoaded: Set<string>;
    onSaveIdentification: (
      unitId: string,
      field: 'series' | 'roadNumber' | 'livery' | 'depot',
      value: string
    ) => Promise<void>;
    onSaveSpec: (unitId: string, field: string, value: string) => Promise<void>;
    onSaveBoolSpec: (
      unitId: string,
      field: 'closeCouplers' | 'digitalShunting',
      value: boolean | null
    ) => Promise<void>;
    onSaveLength: (unitId: string, value: string) => Promise<void>;
    onSaveCategory: (unitId: string, category: string) => Promise<void>;
    onSaveSubcategory: (unitId: string, subcategory: string) => Promise<void>;
    onSaveServiceLevel: (unitId: string, serviceLevel: string) => Promise<void>;
    onDelete?: (unitId: string) => Promise<void>;
    deletePendingId?: string | null;
    onSpecsSaved?: (unitId: string) => Promise<void> | void;
  }

  let {
    units,
    expanded = $bindable([]),
    installedParts,
    editable,
    railwayModelId,
    rollingStockFormState,
    rollingStockSpecLoaded,
    onSaveIdentification,
    onSaveSpec,
    onSaveBoolSpec,
    onSaveLength,
    onSaveCategory,
    onSaveSubcategory,
    onSaveServiceLevel,
    onDelete,
    deletePendingId = null,
    onSpecsSaved
  }: Props = $props();

  let specsDrawerOpenFor = $state<string | null>(null);

  // The section header already names a livery that all units have in common
  const liveryDiffers = $derived(sharedLivery(units) === null);

  function summaryOf(unit: RollingStock): string[] {
    const serviceLevel = unit.service_level
      ? getServiceLevelOptions().find((option) => option.id === unit.service_level)?.label
      : null;
    return [
      serviceLevel,
      unit.length_mm !== null ? `${unit.length_mm} mm` : null,
      liveryDiffers ? unit.livery : null
    ].filter((fact) => fact !== null && fact !== undefined);
  }
</script>

<Accordion.Root type="multiple" bind:value={expanded} class="space-y-2">
  {#each units as unit (unit.id)}
    {@const formState = rollingStockFormState.get(unit.id)}
    {@const specLoaded = rollingStockSpecLoaded.has(unit.id)}
    <AccordionPrimitive.Item
      value={unit.id}
      class="overflow-hidden rounded-lg border border-border bg-card"
    >
      <AccordionPrimitive.Header
        class="border-b border-border bg-card px-3 py-2 data-[state=closed]:rounded-b-lg data-[state=closed]:border-b-transparent"
      >
        {@const isOpen = expanded.includes(unit.id)}
        <RollingStockListItemHeader
          {unit}
          {editable}
          {formState}
          {specLoaded}
          onSaveRoadNumber={(v) => onSaveIdentification(unit.id, 'roadNumber', v)}
          onSaveCategory={(c) => onSaveCategory(unit.id, c)}
          onSaveSubcategory={(s) => onSaveSubcategory(unit.id, s)}
          onEditSpecs={() => {
            specsDrawerOpenFor = unit.id;
          }}
          {onDelete}
          deletePending={deletePendingId === unit.id}
          summary={isOpen ? [] : summaryOf(unit)}
        >
          {#snippet extraActions()}
            <AccordionPrimitive.Trigger
              class="flex size-8 items-center justify-center rounded-sm border border-border text-muted-foreground transition-colors outline-none hover:border-primary hover:text-primary"
              aria-label={isOpen ? m.vehicle_hide_details() : m.vehicle_show_details()}
            >
              <ChevronDown
                class="h-4 w-4 transition-transform duration-300 {isOpen ? 'rotate-180' : ''}"
              />
            </AccordionPrimitive.Trigger>
          {/snippet}
        </RollingStockListItemHeader>
      </AccordionPrimitive.Header>

      <Accordion.Content class="px-3 pt-3 pb-0">
        <RollingStockUnitSpecsGrid
          {unit}
          installed={installedParts(unit)}
          {editable}
          {formState}
          {specLoaded}
          onSaveIdentification={(field, value) => onSaveIdentification(unit.id, field, value)}
          onSaveSpec={(field, value) => onSaveSpec(unit.id, field, value)}
          onSaveBoolSpec={(field, value) => onSaveBoolSpec(unit.id, field, value)}
          onSaveLength={(value) => onSaveLength(unit.id, value)}
          onSaveServiceLevel={(sl) => onSaveServiceLevel(unit.id, sl)}
        />
      </Accordion.Content>
    </AccordionPrimitive.Item>
  {/each}
</Accordion.Root>

{#each units as unit (unit.id)}
  {#if editable}
    <RollingStockSpecsDrawer
      open={specsDrawerOpenFor === unit.id}
      {railwayModelId}
      rollingStockId={unit.id}
      ownedRollingStockId={unit.ownedRollingStockId}
      currentCouplerId={unit.currentCouplerId}
      onClose={() => {
        specsDrawerOpenFor = null;
      }}
      onSaved={() => onSpecsSaved?.(unit.id)}
    />
  {/if}
{/each}
