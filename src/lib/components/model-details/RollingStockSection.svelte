<script lang="ts">
  import type { RailwayModel } from '$lib/types/railway-model';
  import type { RollingStockId } from '$lib/bindings';
  import { commands } from '$lib/bindings';
  import RollingStockCreateDrawer from '$lib/features/rolling-stock-edit/components/RollingStockCreateDrawer.svelte';
  import * as m from '$lib/paraglide/messages';
  import RollingStockSingleUnit from './components/RollingStockSingleUnit.svelte';
  import RollingStockMultiUnit from './components/RollingStockMultiUnit.svelte';
  import { useRollingStockEditor } from './useRollingStockEditor.svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import { sharedLivery, totalLengthMm } from './components/rolling-stock-summary';
  import { toaster } from '$lib/toaster';
  import { Button } from '$lib/components/ui/button';

  import type { InstalledParts } from './components/rolling-stock-unit-specs-form-state';

  interface _Props {
    model: RailwayModel;
    editable?: boolean;
    onModelUpdated?: () => Promise<void> | void;
    /** When true, hides collection-specific fields (e.g. Coupler Type). */
    isWishlist?: boolean;
  }

  const { model, editable = false, onModelUpdated, isWishlist = false }: _Props = $props();

  // Rolling stock editor controller
  const rs = useRollingStockEditor(
    () => model,
    () => onModelUpdated?.()
  );

  $effect(() => {
    if (editable && model.rolling_stock) {
      for (const unit of model.rolling_stock) {
        if (!rs.specLoaded.has(unit.id)) {
          void rs.loadSpec(unit.id);
        }
      }
    }
  });

  let localRollingStockOverride = $state<NonNullable<RailwayModel['rolling_stock']> | null>(null);
  let deletingUnitId = $state<string | null>(null);

  const localRollingStock = $derived(localRollingStockOverride ?? model.rolling_stock ?? []);

  $effect(() => {
    void model.rolling_stock;
    localRollingStockOverride = null;
  });

  const isSingleUnit = $derived(localRollingStock.length === 1);

  let expandedUnitIds = $state<string[]>([]);
  const allExpanded = $derived(
    localRollingStock.every((unit) => expandedUnitIds.includes(unit.id))
  );

  /** What the units of a set have in common, so the rows only need to say what differs */
  const setSummary = $derived.by(() => {
    if (localRollingStock.length < 2) return [];
    const length = totalLengthMm(localRollingStock);
    return [
      m.rolling_stock_unit_count({ count: localRollingStock.length }),
      length !== null ? m.rolling_stock_total_length({ length }) : null,
      sharedLivery(localRollingStock)
    ].filter((fact) => fact !== null);
  });

  let createDrawerOpen = $state(false);

  let couplerNames = $state.raw<Record<string, string>>({});
  let decoderNames = $state.raw<Record<string, string>>({});
  const hasCoupler = $derived(localRollingStock.some((unit) => unit.currentCouplerId));
  const hasDecoder = $derived(localRollingStock.some((unit) => unit.dcc_address));

  // Names of the fitted parts are extras: without them the rest of the page still works.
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

  $effect(() => {
    if (!hasDecoder) return;
    commands
      .getDigitalRollingStocks()
      .then((vehicles) => {
        decoderNames = Object.fromEntries(
          vehicles.map((vehicle) => [
            vehicle.owned_rolling_stock_id,
            `${vehicle.decoder.manufacturer} ${vehicle.decoder.product_code}`
          ])
        );
      })
      .catch((err: unknown) => console.error('Failed to load decoder names:', err));
  });

  function installedParts(unit: RailwayModel['rolling_stock'][number]): InstalledParts {
    return {
      dccAddress: unit.dcc_address ?? null,
      decoder: decoderNames[unit.ownedRollingStockId] ?? null,
      coupler: unit.currentCouplerId ? (couplerNames[unit.currentCouplerId] ?? null) : null
    };
  }

  async function deleteRollingStock(unitId: string) {
    if (deletingUnitId) return;

    const beforeDelete = [...localRollingStock];
    localRollingStockOverride = localRollingStock.filter((unit) => unit.id !== unitId);
    deletingUnitId = unitId;
    const toastId = toaster.loading(m.rolling_stock_delete_loading());

    try {
      await rs.deleteUnit(unitId);
      localRollingStockOverride = null;
      toaster.dismiss(toastId);
      toaster.success(m.rolling_stock_delete_success());
    } catch {
      localRollingStockOverride = beforeDelete;
      toaster.dismiss(toastId);
      toaster.error(m.rolling_stock_delete_error());
    } finally {
      deletingUnitId = null;
    }
  }
</script>

<section class="space-y-3" data-testid="rolling-stock">
  <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
    <div class="flex min-w-0 flex-wrap items-baseline gap-x-2">
      <h2 class="text-base font-semibold text-foreground">{m.rolling_stock_list()}</h2>
      {#if setSummary.length > 0}
        <p class="text-sm text-muted-foreground">{setSummary.join(' · ')}</p>
      {/if}
    </div>
    <div class="flex items-center gap-2">
      {#if localRollingStock.length > 1}
        <Button
          variant="ghost"
          size="sm"
          class="text-muted-foreground"
          onclick={() =>
            (expandedUnitIds = allExpanded ? [] : localRollingStock.map((unit) => unit.id))}
        >
          {allExpanded ? m.rolling_stock_collapse_all() : m.rolling_stock_expand_all()}
        </Button>
      {/if}
      {#if editable && localRollingStock.length > 0}
        <Button
          variant={isSingleUnit ? 'ghost' : 'outline'}
          size="sm"
          onclick={() => (createDrawerOpen = true)}
        >
          <Plus aria-hidden="true" />
          {m.rolling_stock_add_more()}
        </Button>
      {/if}
    </div>
  </div>

  {#if localRollingStock.length > 0}
    {#if isSingleUnit}
      {@const unit = localRollingStock[0]}
      <RollingStockSingleUnit
        {unit}
        installed={installedParts(unit)}
        {editable}
        railwayModelId={model.id}
        formState={rs.formState.get(unit.id)}
        specLoaded={rs.specLoaded.has(unit.id)}
        onSaveIdentification={(field, value) => rs.saveIdentification(unit.id, field, value, unit)}
        onSaveSpec={(field, value) => rs.saveSpec(unit.id, field, value)}
        onSaveBoolSpec={(field, value) => rs.saveBoolSpec(unit.id, field, value)}
        onSaveLength={(value) => rs.saveLength(unit.id, value)}
        onSaveCategory={(category) => rs.saveCategory(unit.id, category)}
        onSaveSubcategory={(subcategory) => rs.saveSubcategory(unit.id, subcategory)}
        onSaveServiceLevel={(sl) => rs.saveServiceLevel(unit.id, sl)}
        onDelete={deleteRollingStock}
        deletePending={deletingUnitId === unit.id}
        onSpecsSaved={async () => {
          await rs.reloadSpec(unit.id);
          await onModelUpdated?.();
        }}
      />
    {:else}
      <RollingStockMultiUnit
        units={localRollingStock}
        bind:expanded={expandedUnitIds}
        {installedParts}
        {editable}
        railwayModelId={model.id}
        rollingStockFormState={rs.formState}
        rollingStockSpecLoaded={rs.specLoaded}
        onSaveIdentification={(unitId, field, value) => {
          const unit = localRollingStock.find((u) => u.id === unitId);
          if (!unit) throw new Error('Rolling stock not found while saving identification');
          return rs.saveIdentification(unitId, field, value, unit);
        }}
        onSaveSpec={(unitId, field, value) => rs.saveSpec(unitId, field, value)}
        onSaveBoolSpec={(unitId, field, value) => rs.saveBoolSpec(unitId, field, value)}
        onSaveLength={(unitId, value) => rs.saveLength(unitId, value)}
        onSaveCategory={(unitId, category) => rs.saveCategory(unitId, category)}
        onSaveSubcategory={(unitId, subcategory) => rs.saveSubcategory(unitId, subcategory)}
        onSaveServiceLevel={(unitId, sl) => rs.saveServiceLevel(unitId, sl)}
        onDelete={deleteRollingStock}
        deletePendingId={deletingUnitId}
        onSpecsSaved={async (unitId) => {
          await rs.reloadSpec(unitId);
          await onModelUpdated?.();
        }}
      />
    {/if}
  {:else if editable}
    <div class="rounded-lg border border-dashed border-border p-8 text-center">
      <Button variant="outline" size="sm" onclick={() => (createDrawerOpen = true)}>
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
  open={createDrawerOpen}
  railwayModelId={model.id}
  showCouplerType={!isWishlist}
  onCreated={(_id: RollingStockId) => {
    void onModelUpdated?.();
  }}
  onClose={() => {
    createDrawerOpen = false;
  }}
/>
