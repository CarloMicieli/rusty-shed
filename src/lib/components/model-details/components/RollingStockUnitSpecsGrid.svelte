<script lang="ts">
  import type { RollingStockCategory, ServiceLevel } from '$lib/bindings';
  import type { RollingStock } from '$lib/types/railway-model';
  import BadgePicker from '$lib/components/BadgePicker.svelte';
  import InPlaceEdit from '$lib/components/InPlaceEdit.svelte';
  import { Button } from '$lib/components/ui/button';
  import { prototypeLibrary } from '$lib/features/prototypes';
  import { filterLiveries, hasServiceLevel } from '$lib/features/prototypes/utils/prototypes';
  import * as m from '$lib/paraglide/messages';
  import {
    DCC_INTERFACE_OPTIONS,
    getControlOptions,
    getCouplingSocketOptions,
    getServiceLevelOptions,
    type LabelledOption
  } from './constants';
  import type { PrototypeChanges } from '../useRollingStockEditor.svelte';
  import { isCarCategory } from './rolling-stock-summary';
  import type {
    InstalledParts,
    RollingStockUnitSpecsFormState
  } from './rolling-stock-unit-specs-form-state';

  interface Field {
    label: string;
    /** What is shown; null when nothing is recorded */
    value: string | null;
    /** Missing for what is changed elsewhere, such as in the specifications drawer */
    edit?:
      | { kind: 'text'; value: string; onSave: (value: string) => Promise<void> }
      | {
          kind: 'pick';
          value: string;
          options: LabelledOption[];
          onSelect: (id: string) => Promise<void>;
        };
  }

  interface Props {
    unit: RollingStock;
    installed: InstalledParts;
    editable: boolean;
    formState: RollingStockUnitSpecsFormState | undefined;
    specLoaded: boolean;
    onSaveIdentification: (field: 'roadNumber' | 'depot', value: string) => Promise<void>;
    onSaveSpec: (field: string, value: string) => Promise<void>;
    onSaveBoolSpec: (
      field: 'closeCouplers' | 'digitalShunting',
      value: boolean | null
    ) => Promise<void>;
    onSaveLength: (value: string) => Promise<void>;
    onSavePrototypeChanges: (changes: PrototypeChanges) => Promise<void>;
  }

  const {
    unit,
    installed,
    editable,
    formState,
    specLoaded,
    onSaveIdentification,
    onSaveSpec,
    onSaveBoolSpec,
    onSaveLength,
    onSavePrototypeChanges
  }: Props = $props();

  let showEmpty = $state(false);

  // Until the specs arrive, what is already known is shown as plain text
  const canEdit = $derived(editable && specLoaded);

  const category = $derived((formState?.category ?? unit.category) as RollingStockCategory | null);
  const isCar = $derived(isCarCategory(category));

  function text(
    label: string,
    value: string | null,
    onSave: (value: string) => Promise<void>
  ): Field {
    return { label, value: value || null, edit: { kind: 'text', value: value ?? '', onSave } };
  }

  function pick(
    label: string,
    id: string | null | undefined,
    options: LabelledOption[],
    onSelect: (id: string) => Promise<void>,
    emptyLabel = m.collection_item_not_recorded()
  ): Field {
    return {
      label,
      value: id ? (options.find((option) => option.id === id)?.label ?? id) : null,
      edit: {
        kind: 'pick',
        value: id ?? '',
        options: options.map((option) =>
          option.id === '' ? { id: '', label: emptyLabel } : option
        ),
        onSelect
      }
    };
  }

  function pickYesNo(
    label: string,
    value: boolean | null,
    onSelect: (value: boolean | null) => Promise<void>
  ): Field {
    return pick(
      label,
      value === null ? '' : value ? 'YES' : 'NO',
      [
        { id: '', label: '' },
        { id: 'YES', label: m.boolean_yes() },
        { id: 'NO', label: m.boolean_no() }
      ],
      (id) => onSelect(id === '' ? null : id === 'YES')
    );
  }

  function materialLabel(value: string | undefined): string | null {
    if (value === 'PLASTIC') return m.model_detail_chassis_plastic();
    if (value === 'METAL_DIE_CAST') return m.model_detail_chassis_metal_die_cast();
    return value || null;
  }

  function yesNo(value: boolean | string | null | undefined): string | null {
    if (value === true || value === 'YES') return m.boolean_yes();
    if (value === false || value === 'NO') return m.boolean_no();
    return null;
  }

  const livery = $derived.by<Field>(() => {
    const field = { label: m.livery(), value: unit.livery || null };
    // Without the list there is nothing to choose from
    if (!formState || !prototypeLibrary.liveries) return field;
    const liveries = filterLiveries(prototypeLibrary.liveries, {
      companyId: formState.railwayCompanyId
    });
    return {
      ...field,
      edit: {
        kind: 'pick',
        value: formState.liveryId ?? '',
        options: [
          { id: '', label: m.collection_item_not_recorded() },
          ...liveries.map(({ id, name }) => ({ id, label: name }))
        ],
        onSelect: (id) => onSavePrototypeChanges({ liveryId: id || null })
      }
    };
  });

  const length = $derived<Field>({
    label: m.rolling_stock_field_length(),
    value: unit.length_mm !== null ? `${unit.length_mm} mm` : null,
    edit: {
      kind: 'text',
      value: unit.length_mm !== null ? String(unit.length_mm) : '',
      onSave: onSaveLength
    }
  });

  /** What the collector fitted, and the nickname: only worth a line when there is one */
  const extras = $derived<Field[]>(
    [
      { label: m.rolling_stock_field_friendly_name(), value: unit.friendly_name || null },
      {
        label: m.digital_roster_table_address(),
        value: installed.dccAddress !== null ? String(installed.dccAddress) : null
      },
      { label: m.digital_roster_decoder_label(), value: installed.decoder },
      { label: m.vehicle_fitted_coupler(), value: installed.coupler }
    ].filter((field) => field.value !== null)
  );

  const facts = $derived<Field[]>([
    // They come from the prototype, which is chosen in the specifications drawer
    { label: m.series_code(), value: unit.series_code || null },
    ...(unit.series_name
      ? [{ label: m.rolling_stock_field_series(), value: unit.series_name }]
      : []),
    livery,
    length,
    ...(hasServiceLevel(category)
      ? [
          pick(
            m.rolling_stock_field_service_level(),
            formState?.serviceLevel ?? unit.service_level,
            getServiceLevelOptions(),
            (id) => onSavePrototypeChanges({ serviceLevel: (id || null) as ServiceLevel | null }),
            m.rolling_stock_as_prototype()
          )
        ]
      : []),
    ...(isCar
      ? []
      : [
          text(m.depot(), unit.depot, (v) => onSaveIdentification('depot', v)),
          pick(
            m.control_type(),
            formState?.control || unit.control_type,
            getControlOptions(),
            (id) => onSaveSpec('control', id)
          )
        ]),
    ...extras
  ]);

  const technical = $derived<Field[]>([
    ...(isCar
      ? []
      : [
          pick(
            m.dcc_interface(),
            formState?.dccInterface || unit.dcc_interface,
            DCC_INTERFACE_OPTIONS,
            (id) => onSaveSpec('dccInterface', id)
          )
        ]),
    pick(
      m.specs_drawer_field_coupling_socket(),
      formState?.couplingSocket || unit.coupling_type,
      getCouplingSocketOptions(),
      (id) => onSaveSpec('couplingSocket', id)
    ),
    pickYesNo(
      m.rolling_stock_field_close_couplers(),
      formState?.closeCouplers ?? unit.close_couplers,
      (value) => onSaveBoolSpec('closeCouplers', value)
    ),
    pickYesNo(
      m.rolling_stock_field_digital_shunting(),
      formState?.digitalShunting ?? unit.digital_shunting,
      (value) => onSaveBoolSpec('digitalShunting', value)
    ),
    { label: m.specs_drawer_field_body_material(), value: materialLabel(formState?.bodyShell) },
    { label: m.specs_drawer_field_chassis_material(), value: materialLabel(formState?.chassis) },
    ...(isCar
      ? []
      : [{ label: m.specs_drawer_field_flywheel(), value: yesNo(formState?.flywheelFitted) }]),
    { label: m.specs_drawer_field_lighting(), value: yesNo(formState?.lights) },
    { label: m.vehicle_interior_lights(), value: yesNo(formState?.interiorLights) },
    { label: m.specs_drawer_field_sprung_buffers(), value: yesNo(formState?.sprungBuffers) },
    {
      label: m.vehicle_minimum_radius(),
      value: formState?.minimumRadius ? `${formState.minimumRadius} mm` : null
    }
  ]);

  const emptyCount = $derived(
    [...facts, ...technical].filter((field) => field.value === null).length
  );
  const visible = (fields: Field[]) =>
    canEdit && showEmpty ? fields : fields.filter((field) => field.value !== null);
  const visibleTechnical = $derived(visible(technical));
</script>

{#snippet list(fields: Field[])}
  <dl class="grid grid-cols-2 gap-x-4 gap-y-3 @md:grid-cols-3 @2xl:grid-cols-4">
    {#each fields as { label, value, edit } (label)}
      <div class="min-w-0">
        <dt class="text-xs text-muted-foreground">{label}</dt>
        <dd class="text-sm break-words text-foreground">
          {#if canEdit && edit?.kind === 'text'}
            <InPlaceEdit
              value={edit.value}
              displayValue={value ?? undefined}
              placeholder={m.collection_item_not_recorded()}
              onSave={edit.onSave}
            />
          {:else if canEdit && edit?.kind === 'pick'}
            <div class="-mx-1.5">
              <BadgePicker value={edit.value} options={edit.options} onSelect={edit.onSelect} />
            </div>
          {:else if value !== null}
            {value}
          {:else}
            <span class="text-muted-foreground italic">{m.collection_item_not_recorded()}</span>
          {/if}
        </dd>
      </div>
    {/each}
  </dl>
{/snippet}

<div class="@container space-y-3 pb-3">
  {@render list(visible(facts))}

  {#if visibleTechnical.length > 0}
    <div class="space-y-3 border-t border-border pt-3">
      <h4 class="font-sans text-sm font-medium tracking-normal text-foreground normal-case">
        {m.vehicle_technical_details()}
      </h4>
      {@render list(visibleTechnical)}
    </div>
  {/if}

  {#if canEdit && (emptyCount > 0 || showEmpty)}
    <Button
      variant="ghost"
      size="sm"
      class="-ml-3 text-muted-foreground"
      aria-expanded={showEmpty}
      onclick={() => (showEmpty = !showEmpty)}
    >
      {showEmpty
        ? m.vehicle_hide_empty_fields()
        : m.vehicle_show_empty_fields({ count: emptyCount })}
    </Button>
  {/if}
</div>
