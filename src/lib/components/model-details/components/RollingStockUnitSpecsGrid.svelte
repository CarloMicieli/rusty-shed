<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { RollingStock } from '$lib/types/railway-model';
  import BadgePicker from '$lib/components/BadgePicker.svelte';
  import DisclosureSection from '$lib/components/DisclosureSection.svelte';
  import InPlaceEdit from '$lib/components/InPlaceEdit.svelte';
  import FeatureFlagSwitch from '$lib/components/FeatureFlagSwitch.svelte';
  import * as m from '$lib/paraglide/messages';
  import { getServiceLevelOptions } from './constants';
  import type {
    InstalledParts,
    RollingStockUnitSpecsFormState
  } from './rolling-stock-unit-specs-form-state';

  interface Option {
    id: string;
    label: string;
  }

  interface Props {
    unit: RollingStock;
    installed: InstalledParts;
    editable: boolean;
    formState: RollingStockUnitSpecsFormState | undefined;
    specLoaded: boolean;
    controlOptions: Option[];
    dccInterfaceOptions: Option[];
    couplingSocketOptions: Option[];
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
    onSaveServiceLevel: (serviceLevel: string) => Promise<void>;
  }

  const {
    unit,
    installed,
    editable,
    formState,
    specLoaded,
    controlOptions,
    dccInterfaceOptions,
    couplingSocketOptions,
    onSaveIdentification,
    onSaveSpec,
    onSaveBoolSpec,
    onSaveLength,
    onSaveServiceLevel
  }: Props = $props();

  const category = $derived(formState?.category ?? unit.category);
  // Cars have no motor, so control, interface, flywheel and depot never apply to them
  const isCar = $derived(category === 'PASSENGER_CAR' || category === 'FREIGHT_CAR');

  const control = $derived(formState?.control || unit.control_type || '');
  const dccInterface = $derived(formState?.dccInterface || unit.dcc_interface || '');
  const couplingSocket = $derived(formState?.couplingSocket || unit.coupling_type || '');
  const closeCouplers = $derived(formState?.closeCouplers ?? unit.close_couplers);
  const digitalShunting = $derived(formState?.digitalShunting ?? unit.digital_shunting);

  const optionLabel = (options: Option[], id: string) =>
    options.find((option) => option.id === id)?.label ?? id;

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

  /** Read here, changed in the specifications drawer */
  const factorySpecs = $derived([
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

  const fittedParts = $derived([
    { label: m.digital_roster_decoder_label(), value: installed.decoder },
    { label: m.vehicle_fitted_coupler(), value: installed.coupler }
  ]);

  const technicalSummary = $derived.by(() => {
    if (editable && !specLoaded) return m.app_loading();
    const recorded = [
      ...(isCar ? [] : [dccInterface || null]),
      couplingSocket || null,
      closeCouplers,
      digitalShunting,
      ...factorySpecs.map((spec) => spec.value)
    ];
    const count = recorded.filter((value) => value !== null).length;
    if (count === 0) return m.collection_item_not_recorded();
    return m.vehicle_specs_recorded({
      recorded: count,
      total: recorded.length
    });
  });

  const flag = (value: boolean | null) =>
    value === true ? 'YES' : value === false ? 'NO' : 'NOT_APPLICABLE';
  const fromFlag = (value: string) => (value === 'YES' ? true : value === 'NO' ? false : null);
</script>

{#snippet fact(label: string, content: Snippet)}
  <div class="min-w-0">
    <dt class="text-xs text-muted-foreground">{label}</dt>
    <dd class="text-sm break-words text-foreground">{@render content()}</dd>
  </div>
{/snippet}

{#snippet loading()}
  <span class="text-muted-foreground italic">{m.app_loading()}</span>
{/snippet}

{#snippet series()}
  {#if editable}
    <InPlaceEdit
      value={unit.series_code}
      placeholder={m.rolling_stock_field_series_code()}
      onSave={(v) => onSaveIdentification('series', v)}
    />
  {:else}
    {unit.series_code}{unit.series_name ? ` — ${unit.series_name}` : ''}
  {/if}
{/snippet}

{#snippet livery()}
  {#if editable}
    <InPlaceEdit
      value={unit.livery ?? ''}
      placeholder={m.livery()}
      onSave={(v) => onSaveIdentification('livery', v)}
    />
  {:else}
    {unit.livery ?? '—'}
  {/if}
{/snippet}

{#snippet length()}
  {#if editable && specLoaded}
    <InPlaceEdit
      value={unit.length_mm != null ? String(unit.length_mm) : ''}
      displayValue={`${unit.length_mm} mm`}
      placeholder={m.placeholder_mm()}
      onSave={onSaveLength}
    />
  {:else if editable}
    {@render loading()}
  {:else}
    {unit.length_mm != null ? `${unit.length_mm} mm` : '—'}
  {/if}
{/snippet}

{#snippet serviceLevel()}
  <BadgePicker
    value={formState?.serviceLevel ?? ''}
    options={getServiceLevelOptions()}
    onSelect={onSaveServiceLevel}
  />
{/snippet}

{#snippet depot()}
  {#if editable}
    <InPlaceEdit
      value={unit.depot ?? ''}
      placeholder={m.depot()}
      onSave={(v) => onSaveIdentification('depot', v)}
    />
  {:else}
    {unit.depot ?? '—'}
  {/if}
{/snippet}

{#snippet controlType()}
  {#if editable && specLoaded}
    <div class="-mx-1.5">
      <BadgePicker
        value={control}
        options={controlOptions}
        onSelect={(id) => onSaveSpec('control', id)}
      />
    </div>
  {:else if editable}
    {@render loading()}
  {:else}
    {optionLabel(controlOptions, control) || '—'}
  {/if}
{/snippet}

{#snippet address()}
  <span class="font-mono">{installed.dccAddress}</span>
{/snippet}

{#snippet interfaceType()}
  {#if editable && specLoaded}
    <div class="-mx-1.5">
      <BadgePicker
        value={dccInterface}
        options={dccInterfaceOptions}
        onSelect={(id) => onSaveSpec('dccInterface', id)}
      />
    </div>
  {:else if editable}
    {@render loading()}
  {:else}
    {optionLabel(dccInterfaceOptions, dccInterface) || '—'}
  {/if}
{/snippet}

{#snippet socket()}
  {#if editable && specLoaded}
    <div class="-mx-1.5">
      <BadgePicker
        value={couplingSocket}
        options={couplingSocketOptions}
        onSelect={(id) => onSaveSpec('couplingSocket', id)}
      />
    </div>
  {:else if editable}
    {@render loading()}
  {:else}
    {optionLabel(couplingSocketOptions, couplingSocket) || '—'}
  {/if}
{/snippet}

{#snippet closeCoupling()}
  <FeatureFlagSwitch
    label={m.rolling_stock_field_close_couplers()}
    value={flag(closeCouplers)}
    compact={true}
    disabled={!editable || !specLoaded}
    onUpdate={(v) => onSaveBoolSpec('closeCouplers', fromFlag(v))}
  />
{/snippet}

{#snippet shunting()}
  <FeatureFlagSwitch
    label={m.rolling_stock_field_digital_shunting()}
    value={flag(digitalShunting)}
    compact={true}
    disabled={!editable || !specLoaded}
    onUpdate={(v) => onSaveBoolSpec('digitalShunting', fromFlag(v))}
  />
{/snippet}

<div class="@container">
  <dl class="grid grid-cols-2 gap-x-4 gap-y-3 pb-3 @md:grid-cols-3">
    {@render fact(m.series_code(), series)}
    {@render fact(m.livery(), livery)}
    {@render fact(m.rolling_stock_field_length(), length)}
    {#if !isCar}
      {@render fact(m.depot(), depot)}
      {@render fact(m.control_type(), controlType)}
    {:else if editable && specLoaded && category === 'PASSENGER_CAR'}
      {@render fact(m.rolling_stock_field_service_level(), serviceLevel)}
    {/if}
    {#if installed.dccAddress !== null}
      {@render fact(m.digital_roster_table_address(), address)}
    {/if}
    {#each fittedParts as { label, value } (label)}
      {#if value}
        <div class="min-w-0">
          <dt class="text-xs text-muted-foreground">{label}</dt>
          <dd class="text-sm break-words text-foreground">{value}</dd>
        </div>
      {/if}
    {/each}
  </dl>

  <DisclosureSection
    title={m.vehicle_technical_details()}
    summary={technicalSummary}
    class="border-t border-border"
  >
    <dl class="grid grid-cols-2 gap-x-4 gap-y-3 @md:grid-cols-3">
      {#if !isCar}
        {@render fact(m.dcc_interface(), interfaceType)}
      {/if}
      {@render fact(m.specs_drawer_field_coupling_socket(), socket)}
      {@render fact(m.rolling_stock_field_close_couplers(), closeCoupling)}
      {@render fact(m.rolling_stock_field_digital_shunting(), shunting)}
      {#each factorySpecs as { label, value } (label)}
        <div class="min-w-0">
          <dt class="text-xs text-muted-foreground">{label}</dt>
          {#if value}
            <dd class="text-sm break-words text-foreground">{value}</dd>
          {:else}
            <dd class="text-sm text-muted-foreground italic">{m.collection_item_not_recorded()}</dd>
          {/if}
        </div>
      {/each}
    </dl>
  </DisclosureSection>
</div>
