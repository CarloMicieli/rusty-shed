<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Settings from '@lucide/svelte/icons/settings';
  import { Button } from '#lib/components/ui/button/index.ts';
  import RailwayCompanyLogo from '#lib/components/RailwayCompanyLogo.svelte';
  import type { SpecsSection } from '../specs-sections';
  import * as m from '#lib/paraglide/messages.js';
  import type { RollingStock } from '#lib/types/railway-model.ts';
  import { getFlag } from '#lib/utils/flags.ts';
  import EditableValue from '#lib/components/spec/EditableValue.svelte';
  import type { UnitFields } from '../utils/unit-fields';
  import UnitActionsMenu from './UnitActionsMenu.svelte';

  interface Props {
    unit: RollingStock;
    /** The epoch of the model */
    epoch: string | null;
    fields: UnitFields;
    editable: boolean;
    onOpenSpecs: (section: SpecsSection) => void;
    onDelete: (unitId: string) => Promise<void>;
    deletePending?: boolean;
  }

  const {
    unit,
    epoch,
    fields,
    editable,
    onOpenSpecs,
    onDelete,
    deletePending = false
  }: Props = $props();

  const shown = $derived(
    [fields.serviceLevel, ...fields.main, ...fields.recorded].filter((field) => field !== null)
  );
</script>

<div class="@container rounded-lg border border-border bg-card" data-testid="unit">
  <div class="flex items-start justify-between gap-3 border-b border-border px-3 py-2">
    <div class="min-w-0 space-y-0.5">
      <div class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
        <span class="text-lg leading-none" aria-hidden="true">{getFlag(unit.country_code)}</span>
        {#if unit.railway_company}
          <RailwayCompanyLogo
            companyId={unit.railway_company_id}
            {epoch}
            label={unit.railway_company}
          >
            <span class="text-sm text-muted-foreground">{unit.railway_company}</span>
          </RailwayCompanyLogo>
        {/if}
        <div class="min-w-0 font-mono font-bold">
          <EditableValue
            field={fields.roadNumber}
            addLabel={m.spec_add_named({ name: fields.roadNumber.label })}
          />
        </div>
      </div>
      <div class="flex flex-wrap items-center gap-x-2 text-sm text-foreground">
        {#if fields.series}
          <EditableValue field={fields.series} />
          <span aria-hidden="true" class="text-muted-foreground">·</span>
        {/if}
        <EditableValue field={fields.type} />
      </div>
    </div>

    {#if editable}
      <div class="flex shrink-0 items-center gap-1">
        <Button
          variant="ghost"
          size="sm"
          class="text-muted-foreground"
          aria-label={m.rolling_stock_edit_specs_button()}
          onclick={() => onOpenSpecs('all')}
        >
          <Settings aria-hidden="true" />
          <span class="hidden @md:inline">{m.rolling_stock_edit_specs_button()}</span>
        </Button>
        <UnitActionsMenu
          {unit}
          name={unit.road_number || unit.series_code}
          {onDelete}
          {deletePending}
        />
      </div>
    {/if}
  </div>

  <div class="space-y-3 p-3">
    <dl class="grid grid-cols-1 gap-x-4 gap-y-3 @xs:grid-cols-2 @2xl:grid-cols-3">
      {#each shown as field (field.id)}
        <div class="min-w-0">
          <dt class="text-xs text-muted-foreground">{field.label}</dt>
          <dd class="text-sm break-words text-foreground"><EditableValue {field} /></dd>
        </div>
      {/each}
    </dl>
    {#if editable}
      <Button
        variant="ghost"
        size="sm"
        class="-ml-3 text-muted-foreground"
        onclick={() => onOpenSpecs('all')}
      >
        <Plus aria-hidden="true" />
        {m.rolling_stock_add_technical_details()}
      </Button>
    {/if}
  </div>
</div>
