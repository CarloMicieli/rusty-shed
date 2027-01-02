<script lang="ts">
  import RailwayCompanyLogo from '#lib/components/RailwayCompanyLogo.svelte';
  import type { SpecsSection } from '../specs-sections';
  import * as m from '#lib/paraglide/messages.js';
  import type { RollingStock } from '#lib/types/railway-model.ts';
  import { getFlag } from '#lib/utils/flags.ts';
  import EditableValue from '#lib/components/spec/EditableValue.svelte';
  import type { Field } from '#lib/utils/fields.ts';
  import type { UnitFields } from '../utils/unit-fields';
  import UnitActionsMenu from './UnitActionsMenu.svelte';

  interface Props {
    units: { unit: RollingStock; fields: UnitFields }[];
    /** The epoch of the model */
    epoch: string | null;
    /** Whether the header of the section already names the company */
    isCompanyShared: boolean;
    editable: boolean;
    onOpenSpecs: (unitId: string, section: SpecsSection) => void;
    onDelete: (unitId: string) => Promise<void>;
    deletePendingId?: string | null;
  }

  const {
    units,
    epoch,
    isCompanyShared,
    editable,
    onOpenSpecs,
    onDelete,
    deletePendingId = null
  }: Props = $props();

  interface Column {
    label: string;
    width: string;
    pick: (fields: UnitFields) => Field | null;
  }

  /** A column is only there when it says something about some unit */
  const columns = $derived<Column[]>(
    [
      {
        label: m.prototypes_class(),
        width: 'minmax(0, 3fr)',
        pick: (fields: UnitFields) => fields.series
      },
      {
        label: m.rolling_stock_field_type(),
        width: 'minmax(0, 3fr)',
        pick: (fields: UnitFields) => fields.type
      },
      {
        label: m.rolling_stock_field_service_level(),
        width: 'minmax(0, 2fr)',
        pick: (fields: UnitFields) => fields.serviceLevel
      },
      {
        label: m.rolling_stock_field_length(),
        width: '6rem',
        pick: (fields: UnitFields) => fields.length
      }
    ].filter(({ pick }) => units.some(({ fields }) => pick(fields) !== null))
  );

  const template = $derived(
    ['1.5rem', 'minmax(0, 4fr)', ...columns.map(({ width }) => width), editable && '2rem']
      .filter(Boolean)
      .join(' ')
  );
</script>

<div
  class="@container rounded-lg border border-border bg-card"
  style:--unit-columns={template}
  data-testid="units"
>
  <!-- Every value has its own label for screen readers, and for narrow windows -->
  <div
    aria-hidden="true"
    class="hidden gap-x-3 border-b border-border px-3 py-2 text-xs text-muted-foreground @2xl:grid @2xl:grid-cols-(--unit-columns)"
  >
    <span></span>
    <span>{m.road_number()}</span>
    {#each columns as { label } (label)}<span>{label}</span>{/each}
  </div>

  <ol class="divide-y divide-border">
    {#each units as { unit, fields }, index (unit.id)}
      {const details = $derived([...fields.main, ...fields.recorded])}
      <li class="px-3 py-2" data-testid="unit">
        <div
          class="relative grid grid-cols-2 items-center gap-x-3 gap-y-1.5 @2xl:grid-cols-(--unit-columns)"
        >
          <span
            class="absolute top-1 left-0 text-sm text-muted-foreground tabular-nums @2xl:static"
          >
            {index + 1}
          </span>
          <div
            class="col-span-2 flex min-w-0 flex-wrap items-center gap-x-2 pr-10 pl-6 @2xl:col-span-1 @2xl:p-0"
          >
            {#if !isCompanyShared}
              <span class="text-sm" aria-hidden="true">{getFlag(unit.country_code)}</span>
              <RailwayCompanyLogo
                companyId={unit.railway_company_id}
                {epoch}
                label={unit.railway_company}
                class="h-5"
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

          {#each columns as { label, pick } (label)}
            {const field = $derived(pick(fields))}
            <div class={['min-w-0 pl-6 @2xl:pl-0', !field && 'hidden @2xl:block']}>
              {#if field}
                <span class="block text-xs text-muted-foreground @2xl:sr-only">{label}</span>
                <EditableValue {field} />
              {/if}
            </div>
          {/each}

          {#if editable}
            <div class="absolute top-0 right-0 @2xl:static">
              <UnitActionsMenu
                {unit}
                name={[index + 1, unit.road_number].filter(Boolean).join(' · ')}
                onEditSpecs={() => onOpenSpecs(unit.id, 'all')}
                {onDelete}
                deletePending={deletePendingId === unit.id}
              />
            </div>
          {/if}
        </div>

        {#if details.length > 0}
          <dl class="mt-1 flex flex-wrap items-center gap-x-5 gap-y-1 pl-6 @2xl:pl-9">
            {#each details as field (field.id)}
              <div class="flex min-w-0 items-center gap-1.5 text-sm">
                <dt class="text-xs text-muted-foreground">{field.label}</dt>
                <dd class="min-w-0 text-foreground"><EditableValue {field} /></dd>
              </div>
            {/each}
          </dl>
        {/if}
      </li>
    {/each}
  </ol>
</div>
