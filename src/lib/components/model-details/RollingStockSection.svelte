<script lang="ts">
  import { onMount } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { commands, type RollingStockId } from '#lib/bindings.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import DecoderDrawer from '#lib/features/dcc-management/components/DecoderDrawer.svelte';
  import { DccManagementState } from '#lib/features/dcc-management/DccManagementState.svelte.ts';
  import type { DigitalVehicle } from '#lib/features/dcc-management/utils/digital-vehicles.ts';
  import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import RollingStockCreateDrawer from '#lib/features/rolling-stock-edit/components/RollingStockCreateDrawer.svelte';
  import RollingStockSpecsDrawer from '#lib/features/rolling-stock-edit/components/RollingStockSpecsDrawer.svelte';
  import type { SpecsSection } from '#lib/features/rolling-stock-edit/specs-sections.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { toaster } from '#lib/toaster.ts';
  import type { RailwayModel, RollingStock } from '#lib/types/railway-model.ts';
  import { getFlag } from '#lib/utils/flags.ts';
  import EditableValue from './components/EditableValue.svelte';
  import type { Field } from './components/fields';
  import { seriesLabel, sharedFacts } from '#lib/utils/rolling-stock-summary.ts';
  import type { InstalledParts } from './components/rolling-stock-unit-specs-form-state';
  import RollingStockMultiUnit from './components/RollingStockMultiUnit.svelte';
  import RollingStockSingleUnit from './components/RollingStockSingleUnit.svelte';
  import SharedClassDrawer from './components/SharedClassDrawer.svelte';
  import { liveryOptions, unitFields } from './components/unit-fields';
  import type { RollingStockEditor } from './useRollingStockEditor.svelte';

  const prototypeLibrary = getPrototypeLibrary();

  interface Props {
    model: RailwayModel;
    editor: RollingStockEditor;
    editable?: boolean;
    onModelUpdated?: () => Promise<void> | void;
    /** When true, hides collection-specific fields (e.g. Coupler Type). */
    isWishlist?: boolean;
  }

  const { model, editor, editable = false, onModelUpdated, isWishlist = false }: Props = $props();

  onMount(() => {
    // The liveries to choose from
    if (editable) void prototypeLibrary.load();
  });

  let deletingUnitId = $state<string | null>(null);

  // Gone at once; if deleting fails it comes back
  const units = $derived(model.rolling_stock.filter((unit) => unit.id !== deletingUnitId));
  const isSingle = $derived(units.length === 1);
  const shared = $derived(sharedFacts(units));

  // ── Fitted parts ────────────────────────────────────────────────────────────
  // Their names are extras: without them the rest of the page still works.

  let couplerNames = $state.raw<Record<string, string>>({});
  let decoderNames = $state.raw<Record<string, string>>({});
  const hasCoupler = $derived(units.some((unit) => unit.currentCouplerId));
  const hasDecoder = $derived(units.some((unit) => unit.dcc_address));

  $effect(() => {
    if (!hasCoupler) return;
    commands
      .getCouplerTypes(null)
      .then((types) => {
        couplerNames = Object.fromEntries(
          types.map((type) => [type.id, `${type.manufacturer} ${type.name}`])
        );
      })
      .catch((err: unknown) => console.error('Failed to load coupler names:', err));
  });

  async function loadDecoderNames() {
    try {
      const vehicles = await commands.getDigitalRollingStocks(getLocale());
      decoderNames = Object.fromEntries(
        vehicles.map((vehicle) => [
          vehicle.owned_rolling_stock_id,
          `${vehicle.decoder.manufacturer} ${vehicle.decoder.product_code}`
        ])
      );
    } catch (err) {
      console.error('Failed to load decoder names:', err);
    }
  }

  $effect(() => {
    if (hasDecoder) void loadDecoderNames();
  });

  function installedParts(unit: RollingStock): InstalledParts {
    return {
      dccAddress: unit.dcc_address ?? null,
      decoder: decoderNames[unit.ownedRollingStockId] ?? null,
      coupler: unit.currentCouplerId ? (couplerNames[unit.currentCouplerId] ?? null) : null
    };
  }

  // ── Drawers ─────────────────────────────────────────────────────────────────

  let isCreateOpen = $state(false);
  let isClassOpen = $state(false);

  // The unit stays set after closing, as the drawer still has to give the focus back
  let isSpecsOpen = $state(false);
  let specsUnitId = $state<string | null>(null);
  let specsSection = $state<SpecsSection>('all');
  const specsUnit = $derived(units.find((unit) => unit.id === specsUnitId) ?? null);

  function openSpecs(unitId: string, section: SpecsSection) {
    specsUnitId = unitId;
    specsSection = section;
    isSpecsOpen = true;
  }

  const roster = new DccManagementState();
  let decoderVehicle = $state.raw<DigitalVehicle | null>(null);

  async function openDecoder(unit: RollingStock) {
    await roster.load();
    const vehicle = roster.vehicles.find(({ id }) => id === unit.ownedRollingStockId);
    if (roster.error || !vehicle) toaster.error(m.dcc_management_error_load());
    else decoderVehicle = vehicle;
  }

  async function closeDecoder() {
    decoderVehicle = null;
    await Promise.all([loadDecoderNames(), onModelUpdated?.()]);
  }

  // ── Fields ──────────────────────────────────────────────────────────────────

  const unitsWithFields = $derived(
    units.map((unit) => ({
      unit,
      fields: unitFields(unit, {
        editor,
        editable,
        liveries: prototypeLibrary.liveries,
        installed: installedParts(unit),
        shared,
        isSingle,
        onOpenSpecs: (section) => openSpecs(unit.id, section),
        onOpenDecoder: () => void openDecoder(unit)
      })
    }))
  );

  const unitIds = $derived(units.map((unit) => unit.id));
  /** Only when all units can be changed */
  const sharedForm = $derived(
    editable && unitIds.every((id) => editor.specLoaded.has(id))
      ? editor.formState.get(unitIds[0])
      : undefined
  );

  /** What the units of a set have in common, so the rows only need to say what differs */
  const sharedFields = $derived.by((): Field[] => {
    if (units.length < 2) return [];
    const fields: Field[] = [];
    if (shared.series) {
      fields.push({
        id: 'series',
        label: m.prototypes_class(),
        value: seriesLabel(units[0]),
        edit: sharedForm ? { kind: 'open', onOpen: () => (isClassOpen = true) } : undefined
      });
    }
    if (shared.livery && (units[0].livery || editable)) {
      fields.push({
        id: 'livery',
        label: m.livery(),
        value: units[0].livery || null,
        edit:
          sharedForm && prototypeLibrary.liveries
            ? {
                kind: 'pick',
                value: sharedForm.liveryId ?? '',
                options: liveryOptions(prototypeLibrary.liveries, sharedForm.railwayCompanyId),
                note: m.spec_applies_to_all({ count: units.length }),
                onSelect: (id) => editor.savePrototypeChanges(unitIds, { liveryId: id || null })
              }
            : undefined
      });
    }
    return fields;
  });

  async function deleteRollingStock(unitId: string) {
    if (deletingUnitId) return;

    deletingUnitId = unitId;
    const toastId = toaster.loading(m.rolling_stock_delete_loading());
    try {
      await editor.deleteUnit(unitId);
      toaster.success(m.rolling_stock_delete_success());
    } catch {
      toaster.error(m.rolling_stock_delete_error());
    } finally {
      toaster.dismiss(toastId);
      deletingUnitId = null;
    }
  }
</script>

<section class="space-y-3" data-testid="rolling-stock">
  <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
    <div class="flex min-w-0 flex-wrap items-center gap-x-2">
      <h2 class="text-base font-semibold text-foreground">{m.rolling_stock_list()}</h2>
      {#if units.length > 1}
        <div
          class="flex min-w-0 flex-wrap items-center gap-x-2 text-sm text-muted-foreground"
          data-testid="shared-facts"
        >
          <span>{m.rolling_stock_unit_count({ count: units.length })}</span>
          {#if shared.company && units[0].railway_company}
            <span aria-hidden="true">·</span>
            <span>
              <span aria-hidden="true">{getFlag(units[0].country_code)}</span>
              {units[0].railway_company}
            </span>
          {/if}
          {#each sharedFields as field (field.id)}
            <span aria-hidden="true">·</span>

            <EditableValue {field} addLabel={m.spec_add_named({ name: field.label })} />
          {/each}
        </div>
      {/if}
    </div>
    {#if editable && units.length > 0}
      <Button
        variant={isSingle ? 'ghost' : 'outline'}
        size="sm"
        onclick={() => (isCreateOpen = true)}
      >
        <Plus aria-hidden="true" />
        {m.rolling_stock_add_more()}
      </Button>
    {/if}
  </div>

  {#if editable && editor.loadFailed}
    <div
      role="alert"
      class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border bg-card px-3 py-2 text-sm"
    >
      <span>{m.rolling_stock_specs_load_error()}</span>
      <Button variant="outline" size="sm" onclick={() => void editor.loadSpecs(unitIds)}>
        {m.collection_toast_retry()}
      </Button>
    </div>
  {/if}

  {#if isSingle}
    {const { unit, fields } = $derived(unitsWithFields[0])}
    <RollingStockSingleUnit
      {unit}
      {fields}
      {editable}
      onOpenSpecs={(section) => openSpecs(unit.id, section)}
      onDelete={deleteRollingStock}
      deletePending={deletingUnitId !== null}
    />
  {:else if units.length > 0}
    <RollingStockMultiUnit
      units={unitsWithFields}
      isCompanyShared={shared.company}
      {editable}
      onOpenSpecs={openSpecs}
      onDelete={deleteRollingStock}
      deletePendingId={deletingUnitId}
    />
  {:else if editable}
    <div class="rounded-lg border border-dashed border-border p-8 text-center">
      <Button variant="outline" size="sm" onclick={() => (isCreateOpen = true)}>
        <Plus aria-hidden="true" />
        {m.rolling_stock_add_cta()}
      </Button>
    </div>
  {:else}
    <div class="rounded-lg border border-border bg-card/40 p-4">
      <p class="text-sm text-muted-foreground italic">{m.no_additional_details()}</p>
    </div>
  {/if}
</section>

<RollingStockCreateDrawer
  open={isCreateOpen}
  railwayModelId={model.id}
  showCouplerType={!isWishlist}
  onCreated={(_id: RollingStockId) => {
    void onModelUpdated?.();
  }}
  onClose={() => {
    isCreateOpen = false;
  }}
/>

{#if editable && specsUnit}
  <RollingStockSpecsDrawer
    open={isSpecsOpen}
    railwayModelId={model.id}
    rollingStockId={specsUnit.id}
    ownedRollingStockId={specsUnit.ownedRollingStockId}
    currentCouplerId={specsUnit.currentCouplerId}
    section={specsSection}
    showCouplerType={!isWishlist}
    onClose={() => (isSpecsOpen = false)}
    onSaved={async () => {
      await editor.reloadSpec(specsUnit.id);
      await onModelUpdated?.();
    }}
  />
{/if}

{#if isClassOpen}
  <SharedClassDrawer {unitIds} {editor} onClose={() => (isClassOpen = false)} />
{/if}

{#if decoderVehicle}
  <DecoderDrawer
    {roster}
    vehicle={decoderVehicle}
    onClose={() => void closeDecoder()}
    onRecordPurchase={() => void goto(resolve('dcc-management'))}
  />
{/if}
