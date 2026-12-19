<script lang="ts">
  import type { RailwayModel } from '$lib/types/railway-model';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '$lib/components/ui/tabs';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import type { Language, RollingStockId } from '$lib/bindings';
  import { commands } from '$lib/bindings';
  import RollingStockCreateDrawer from '$lib/features/rolling-stock-edit/components/RollingStockCreateDrawer.svelte';
  import * as m from '$lib/paraglide/messages';
  import ModelDetailsTab from './components/ModelDetailsTab.svelte';
  import RollingStockSingleUnit from './components/RollingStockSingleUnit.svelte';
  import RollingStockMultiUnit from './components/RollingStockMultiUnit.svelte';
  import { useRollingStockEditor } from './useRollingStockEditor.svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import { toaster } from '$lib/toaster';
  import { Button } from '$lib/components/ui/button';

  import type { Snippet } from 'svelte';
  import type { InstalledParts } from './components/rolling-stock-unit-specs-form-state';

  interface _Props {
    model: RailwayModel;
    editable?: boolean;
    onModelUpdated?: () => Promise<void> | void;
    onError?: (error: string) => void;
    /** When true, hides collection-specific fields (e.g. Coupler Type). */
    isWishlist?: boolean;
    /** Lesser facts about the model, shown under its description */
    modelFacts?: Snippet;
  }

  const {
    model,
    editable = false,
    onModelUpdated,
    onError,
    isWishlist = false,
    modelFacts
  }: _Props = $props();

  const currentLocale = getLocale() as Language;

  // Tab state
  let activeTab = $state<'details' | 'rolling-stock'>('details');

  // Details tab state (derived from model)
  const localDetails = $derived(model.details ?? '');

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

  // Option lists for rolling stock fields
  const controlOptions: { id: string; label: string }[] = [
    { id: '', label: '—' },
    { id: 'DCC_READY', label: m.model_detail_control_dcc_ready() },
    { id: 'DCC_FITTED', label: m.model_detail_control_dcc_fitted() },
    { id: 'DCC_SOUND', label: m.model_detail_control_dcc_sound() },
    { id: 'NO_DCC', label: m.model_detail_control_analogue() }
  ];

  const dccInterfaceOptions: { id: string; label: string }[] = [
    { id: '', label: '—' },
    { id: 'NEM_651', label: 'NEM 651' },
    { id: 'NEM_652', label: 'NEM 652' },
    { id: 'NEM_654', label: 'NEM 654' },
    { id: 'PLUX_8', label: 'PLUX 8' },
    { id: 'PLUX_12', label: 'PLUX 12' },
    { id: 'PLUX_16', label: 'PLUX 16' },
    { id: 'PLUX_22', label: 'PLUX 22' },
    { id: 'NEXT_18', label: 'Next18' },
    { id: 'NEXT_18_S', label: 'Next18-S' },
    { id: 'MTC_21', label: 'MTC 21' }
  ];

  const couplingSocketOptions: { id: string; label: string }[] = [
    { id: '', label: '—' },
    { id: 'NONE', label: m.model_detail_coupler_none() },
    { id: 'NEM_355', label: 'NEM 355' },
    { id: 'NEM_356', label: 'NEM 356' },
    { id: 'NEM_357', label: 'NEM 357' },
    { id: 'NEM_359', label: 'NEM 359' },
    { id: 'NEM_360', label: 'NEM 360' },
    { id: 'NEM_362', label: 'NEM 362' },
    { id: 'NEM_365', label: 'NEM 365' }
  ];

  async function saveDetails(value: string) {
    try {
      await commands.updateRailwayModelText({
        railwayModelId: model.id,
        field: 'Details',
        value,
        lang: getLocale()
      });
    } catch {
      onError?.(m.details_save_failed());
      throw new Error('Failed to save details');
    }
    await onModelUpdated?.();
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

<Tabs bind:value={activeTab} class="w-full">
  <TabsList class="grid h-auto w-full grid-cols-2 rounded-lg border border-border bg-card p-1">
    <TabsTrigger
      value="details"
      class="min-h-9 rounded-md text-sm text-muted-foreground transition-colors
        data-[state=active]:bg-primary/10 data-[state=active]:text-[color:var(--primary-text,var(--primary))] data-[state=active]:shadow-none"
    >
      {m.railway_model_details()}
    </TabsTrigger>
    <TabsTrigger
      value="rolling-stock"
      class="min-h-9 rounded-md text-sm text-muted-foreground transition-colors
        data-[state=active]:bg-primary/10 data-[state=active]:text-[color:var(--primary-text,var(--primary))] data-[state=active]:shadow-none"
    >
      {m.rolling_stock_list()}
      {#if localRollingStock.length > 1}({localRollingStock.length}){/if}
    </TabsTrigger>
  </TabsList>

  <!-- ── Tab 1: Model Details ───────────────────────────────────────────── -->
  <TabsContent value="details" class="mt-2">
    <ModelDetailsTab
      details={localDetails}
      detailsLang={model.detailsLang}
      {currentLocale}
      {editable}
      onSave={saveDetails}
    />
    {@render modelFacts?.()}
  </TabsContent>

  <!-- ── Tab 2: Rolling Stock ───────────────────────────────────────────── -->
  <TabsContent value="rolling-stock" class="mt-2">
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
          {controlOptions}
          {dccInterfaceOptions}
          {couplingSocketOptions}
          onSaveIdentification={(field, value) =>
            rs.saveIdentification(unit.id, field, value, unit)}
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
          {installedParts}
          {editable}
          railwayModelId={model.id}
          rollingStockFormState={rs.formState}
          rollingStockSpecLoaded={rs.specLoaded}
          {controlOptions}
          {dccInterfaceOptions}
          {couplingSocketOptions}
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

      {#if editable}
        <div class="mt-4 flex justify-start">
          <Button variant="outline" size="sm" onclick={() => (createDrawerOpen = true)}>
            <Plus aria-hidden="true" />
            {m.rolling_stock_add_more()}
          </Button>
        </div>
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
  </TabsContent>
</Tabs>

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
