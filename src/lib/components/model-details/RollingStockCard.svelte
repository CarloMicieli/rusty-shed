<script lang="ts">
  import type {
    Control,
    DccInterface,
    LengthOverBuffers,
    OwnedRollingStockView,
    RailwayModelId,
    RailwayModelView_Serialize,
    RollingStockCategory,
    RollingStockView,
    TechnicalSpecifications
  } from '$lib/bindings';
  import { commands } from '$lib/bindings';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import * as m from '$lib/paraglide/messages';
  import { settingsState } from '$lib/features/settings/SettingsState.svelte';
  import RollingStockCardHeader from './components/RollingStockCardHeader.svelte';
  import RollingStockIdentificationFields from './components/RollingStockIdentificationFields.svelte';
  import { getControlOptions, DCC_INTERFACE_OPTIONS } from './components/constants';
  import RollingStockTechnicalSpecs from './components/RollingStockTechnicalSpecs.svelte';
  import RollingStockSpecsDrawer from '$lib/features/rolling-stock-edit/components/RollingStockSpecsDrawer.svelte';
  import { getEditContext } from './editContext.svelte';

  interface Props {
    rollingStock: OwnedRollingStockView;
    /** Parent railway model id — required to save identification changes. */
    railwayModelId: RailwayModelId;
    /** When true, identification fields are editable in-place. */
    editable?: boolean;
  }

  let { rollingStock, railwayModelId, editable = false }: Props = $props();

  const editCtx = getEditContext();

  let isExpanded = $state(false);
  let specsLoaded = $state(false);

  interface RollingStockOverrides {
    series?: string;
    roadNumber?: string;
    livery?: string;
    depot?: string;
    control?: Control | null;
    dccInterface?: DccInterface | null;
    category?: RollingStockCategory | null;
    subcategory?: string | null;
    lengthMm?: string;
    lengthInches?: string;
    currentCouplerId?: string | null;
  }

  interface RollingStockSnapshot {
    series: string;
    roadNumber: string;
    livery: string;
    depot: string;
    control: Control | null;
    dccInterface: DccInterface | null;
    category: RollingStockCategory | null;
    subcategory: string | null;
    lengthMm: string;
    lengthInches: string;
    currentCouplerId: string | null;
  }

  let rollingStockOverrides = $state<RollingStockOverrides>({});
  let previousRollingStockSnapshot: RollingStockSnapshot | null = null;

  // ── Identification / Control fields (from OwnedRollingStockView) ─────────────
  const localSeries = $derived.by(() =>
    resolveOverride(rollingStockOverrides.series, rollingStock.series ?? '')
  );
  const localRoadNumber = $derived.by(() =>
    resolveOverride(rollingStockOverrides.roadNumber, rollingStock.roadNumber ?? '')
  );
  const localLivery = $derived.by(() =>
    resolveOverride(rollingStockOverrides.livery, rollingStock.livery ?? '')
  );
  const localDepot = $derived.by(() =>
    resolveOverride(rollingStockOverrides.depot, rollingStock.depot ?? '')
  );
  const localControl = $derived.by(() =>
    resolveOverride(rollingStockOverrides.control, rollingStock.control ?? null)
  );
  const localDccInterface = $derived.by(() =>
    resolveOverride(rollingStockOverrides.dccInterface, rollingStock.dccInterface ?? null)
  );
  const localCategory = $derived.by(() =>
    resolveOverride(rollingStockOverrides.category, rollingStock.category ?? null)
  );
  const localSubcategory = $derived.by(() =>
    resolveOverride(rollingStockOverrides.subcategory, rollingStock.subcategory ?? null)
  );
  let localIsDummy = $state(false);
  const localLengthMm = $derived.by(() =>
    resolveOverride(
      rollingStockOverrides.lengthMm,
      extractMm(rollingStock.lengthOverBuffers ?? null)
    )
  );
  const localLengthInches = $derived.by(() =>
    resolveOverride(
      rollingStockOverrides.lengthInches,
      extractInches(rollingStock.lengthOverBuffers ?? null)
    )
  );

  // ── Additional identification fields (loaded via getRailwayModelById on first expand) ─
  let localPrototypeSeries = $state<string | null>(null);
  let localFriendlyName = $state<string | null>(null);

  // ── Technical spec fields (loaded via getRailwayModelById on first expand) ───
  let localFlywheelFitted = $state<'YES' | 'NO' | null>(null);
  let localSprungBuffers = $state<'YES' | 'NO' | null>(null);
  let localBodyShell = $state<string | null>(null);
  let localChassis = $state<string | null>(null);
  /** Not edited here, but sent with every save so that it is not cleared. */
  let minimumRadius: number | null = null;
  let localInteriorLights = $state<'YES' | 'NO' | null>(null);
  let localLights = $state<'YES' | 'NO' | null>(null);
  let localCouplingSocket = $state<string | null>(null);
  let localCloseCouplers = $state<'YES' | 'NO' | null>(null);
  let localDigitalShunting = $state<'YES' | 'NO' | null>(null);
  const localCurrentCoupler = $derived.by(() =>
    resolveOverride(rollingStockOverrides.currentCouplerId, rollingStock.currentCouplerId ?? null)
  );

  // ── US5: derived edit-permission flag ────────────────────────────────────────
  /** True when no other card is editing, or when this specific card is the active one. */
  const canEdit = $derived(
    editable && (editCtx.activeEditId === null || editCtx.activeEditId === rollingStock.id)
  );

  // ── Prop reconciliation ───────────────────────────────────────────────────────
  $effect(() => {
    const nextSnapshot = buildRollingStockSnapshot(rollingStock);
    const previousSnapshot = previousRollingStockSnapshot;

    if (previousSnapshot) {
      if (previousSnapshot.series !== nextSnapshot.series) rollingStockOverrides.series = undefined;
      if (previousSnapshot.roadNumber !== nextSnapshot.roadNumber)
        rollingStockOverrides.roadNumber = undefined;
      if (previousSnapshot.livery !== nextSnapshot.livery) rollingStockOverrides.livery = undefined;
      if (previousSnapshot.depot !== nextSnapshot.depot) rollingStockOverrides.depot = undefined;
      if (previousSnapshot.control !== nextSnapshot.control)
        rollingStockOverrides.control = undefined;
      if (previousSnapshot.dccInterface !== nextSnapshot.dccInterface)
        rollingStockOverrides.dccInterface = undefined;
      if (previousSnapshot.category !== nextSnapshot.category)
        rollingStockOverrides.category = undefined;
      if (previousSnapshot.subcategory !== nextSnapshot.subcategory)
        rollingStockOverrides.subcategory = undefined;
      if (previousSnapshot.lengthMm !== nextSnapshot.lengthMm)
        rollingStockOverrides.lengthMm = undefined;
      if (previousSnapshot.lengthInches !== nextSnapshot.lengthInches)
        rollingStockOverrides.lengthInches = undefined;
      if (previousSnapshot.currentCouplerId !== nextSnapshot.currentCouplerId)
        rollingStockOverrides.currentCouplerId = undefined;
    }

    previousRollingStockSnapshot = nextSnapshot;
  });

  // ── Specs drawer ──────────────────────────────────────────────────────────────
  let specsDrawerOpen = $state(false);

  // ── Helpers ───────────────────────────────────────────────────────────────────
  function extractMm(lob: LengthOverBuffers | null | undefined): string {
    if (!lob?.millimeters) return '';
    const val = lob.millimeters;
    // Runtime: Rust's custom serde serializes Length as a float number directly
    if (typeof val === 'number') return String(val);
    // Handle string representation
    if (typeof val === 'string') return val;
    // Fallback: handle tagged union format (for type safety)
    if (typeof val === 'object' && val !== null && 'Millimeters' in val) {
      return String((val as Record<string, unknown>).Millimeters);
    }
    return '';
  }

  function extractInches(lob: LengthOverBuffers | null | undefined): string {
    if (!lob?.inches) return '';
    const val = lob.inches;
    // Runtime: Rust's custom serde serializes Length as a float number directly
    if (typeof val === 'number') return String(val);
    // Handle string representation
    if (typeof val === 'string') return val;
    // Fallback: handle tagged union format (for type safety)
    if (typeof val === 'object' && val !== null && 'Inches' in val) {
      return String((val as Record<string, unknown>).Inches);
    }
    return '';
  }

  function resolveOverride<T>(override: T | undefined, fallback: T): T {
    return override !== undefined ? override : fallback;
  }

  function buildRollingStockSnapshot(stock: OwnedRollingStockView): RollingStockSnapshot {
    return {
      series: stock.series ?? '',
      roadNumber: stock.roadNumber ?? '',
      livery: stock.livery ?? '',
      depot: stock.depot ?? '',
      control: stock.control ?? null,
      dccInterface: stock.dccInterface ?? null,
      category: stock.category ?? null,
      subcategory: stock.subcategory ?? null,
      lengthMm: extractMm(stock.lengthOverBuffers ?? null),
      lengthInches: extractInches(stock.lengthOverBuffers ?? null),
      currentCouplerId: stock.currentCouplerId ?? null
    };
  }

  function displayLength(): string {
    return settingsState.settings.measureUnit === 'Metric' ? localLengthMm : localLengthInches;
  }

  function featureFlagToBool(v: 'YES' | 'NO' | null): boolean | null {
    if (v === 'YES') return true;
    if (v === 'NO') return false;
    return null;
  }

  // ── Tech spec loading ─────────────────────────────────────────────────────────
  async function loadTechSpecs() {
    specsLoaded = true;
    const commandResult: unknown = await commands.getRailwayModelById(railwayModelId, getLocale());
    const result =
      commandResult !== null &&
      typeof commandResult === 'object' &&
      'status' in commandResult &&
      commandResult.status === 'ok' &&
      'data' in commandResult
        ? (commandResult.data as RailwayModelView_Serialize | null)
        : (commandResult as RailwayModelView_Serialize | null);
    if (!result) return;

    const rsView = result.rollingStock.find((r: RollingStockView) => {
      if ('locomotive' in r && r.locomotive) return r.locomotive.id === rollingStock.rollingStockId;
      if ('electricMultipleUnit' in r && r.electricMultipleUnit)
        return r.electricMultipleUnit.id === rollingStock.rollingStockId;
      if ('freightCar' in r && r.freightCar) return r.freightCar.id === rollingStock.rollingStockId;
      if ('passengerCar' in r && r.passengerCar)
        return r.passengerCar.id === rollingStock.rollingStockId;
      if ('railcar' in r && r.railcar) return r.railcar.id === rollingStock.rollingStockId;
      return false;
    });
    if (!rsView) return;

    // Extract prototype series and friendly_name
    if ('locomotive' in rsView && rsView.locomotive) {
      localPrototypeSeries = rsView.locomotive.series ?? null;
      localFriendlyName = rsView.locomotive.friendly_name ?? null;
      localIsDummy = rsView.locomotive.is_dummy;
    } else if ('electricMultipleUnit' in rsView && rsView.electricMultipleUnit) {
      localPrototypeSeries = rsView.electricMultipleUnit.series ?? null;
      localFriendlyName = rsView.electricMultipleUnit.friendly_name ?? null;
      localIsDummy = rsView.electricMultipleUnit.is_dummy;
    } else if ('freightCar' in rsView && rsView.freightCar) {
      localPrototypeSeries = null;
      localFriendlyName = rsView.freightCar.friendly_name ?? null;
      localIsDummy = false;
    } else if ('passengerCar' in rsView && rsView.passengerCar) {
      localPrototypeSeries = rsView.passengerCar.series ?? null;
      localFriendlyName = rsView.passengerCar.friendly_name ?? null;
      localIsDummy = false;
    } else if ('railcar' in rsView && rsView.railcar) {
      localPrototypeSeries = rsView.railcar.series ?? null;
      localFriendlyName = rsView.railcar.friendly_name ?? null;
      localIsDummy = rsView.railcar.is_dummy;
    }

    let ts: TechnicalSpecifications | null = null;
    if ('locomotive' in rsView && rsView.locomotive)
      ts = rsView.locomotive.technical_specifications;
    else if ('electricMultipleUnit' in rsView && rsView.electricMultipleUnit)
      ts = rsView.electricMultipleUnit.technical_specifications;
    else if ('freightCar' in rsView && rsView.freightCar)
      ts = rsView.freightCar.technical_specifications;
    else if ('passengerCar' in rsView && rsView.passengerCar)
      ts = rsView.passengerCar.technical_specifications;
    else if ('railcar' in rsView && rsView.railcar) ts = rsView.railcar.technical_specifications;

    const coupling = ts?.coupling;
    localFlywheelFitted =
      ts?.flywheel_fitted === 'YES' ? 'YES' : ts?.flywheel_fitted === 'NO' ? 'NO' : null;
    localSprungBuffers =
      ts?.sprung_buffers === 'YES' ? 'YES' : ts?.sprung_buffers === 'NO' ? 'NO' : null;
    localBodyShell = ts?.body_shell ?? null;
    localChassis = ts?.chassis ?? null;
    minimumRadius = ts?.minimum_radius ? Number(ts.minimum_radius) : null;
    localInteriorLights =
      ts?.interior_lights === 'YES' ? 'YES' : ts?.interior_lights === 'NO' ? 'NO' : null;
    localLights = ts?.lights === 'YES' ? 'YES' : ts?.lights === 'NO' ? 'NO' : null;
    localCouplingSocket = coupling?.socket ?? null;
    localCloseCouplers =
      coupling?.close_couplers === 'YES' ? 'YES' : coupling?.close_couplers === 'NO' ? 'NO' : null;
    localDigitalShunting =
      coupling?.digital_shunting === 'YES'
        ? 'YES'
        : coupling?.digital_shunting === 'NO'
          ? 'NO'
          : null;
  }

  // ── Card toggle ───────────────────────────────────────────────────────────────
  function toggleExpand() {
    isExpanded = !isExpanded;
    if (isExpanded && !specsLoaded) {
      void loadTechSpecs();
    }
  }

  // ── US5: active-edit tracking ─────────────────────────────────────────────────
  function onFieldActivate() {
    editCtx.setActive(rollingStock.id);
  }

  function onFieldDeactivate() {
    editCtx.clearActive();
  }

  // ── Save: identification fields ───────────────────────────────────────────────
  async function saveIdentificationField(
    field: 'series' | 'roadNumber' | 'livery' | 'depot',
    value: string
  ) {
    const seriesCode = field === 'series' ? value : localSeries;
    const roadNumber = field === 'roadNumber' ? value || null : localRoadNumber || null;
    const livery = field === 'livery' ? value || null : localLivery || null;
    const depot = field === 'depot' ? value || null : localDepot || null;

    await commands.updateRollingStockIdentification({
      railwayModelId,
      rollingStockId: rollingStock.rollingStockId,
      seriesCode,
      roadNumber,
      livery,
      depot
    });

    if (field === 'series') rollingStockOverrides.series = value;
    else if (field === 'roadNumber') rollingStockOverrides.roadNumber = value;
    else if (field === 'livery') rollingStockOverrides.livery = value;
    else if (field === 'depot') rollingStockOverrides.depot = value;
  }

  // ── Save: category ────────────────────────────────────────────────────────────
  async function saveCategory(newCategory: RollingStockCategory) {
    const prev = localCategory;
    rollingStockOverrides.category = newCategory;
    try {
      await commands.updateRollingStockCategory({
        railwayModelId,
        rollingStockId: rollingStock.rollingStockId,
        category: newCategory
      });
    } catch {
      rollingStockOverrides.category = prev;
      throw new Error('Failed to save category');
    }
    rollingStockOverrides.subcategory = null;
  }

  // ── Save: subcategory ─────────────────────────────────────────────────────────
  async function saveSubcategory(value: string) {
    const prev = localSubcategory;
    rollingStockOverrides.subcategory = value || null;
    try {
      await commands.updateRollingStockSubcategory({
        railwayModelId,
        rollingStockId: rollingStock.rollingStockId,
        subcategory: value
      });
    } catch {
      rollingStockOverrides.subcategory = prev;
      throw new Error('Failed to save subcategory');
    }
  }

  // ── Save: DCC / control fields ────────────────────────────────────────────────
  async function saveControl(id: string) {
    const control = id === '' ? null : (id as Control);
    await commands.updateRollingStockDcc({
      railwayModelId,
      rollingStockId: rollingStock.rollingStockId,
      control,
      dccInterface: localDccInterface,
      lengthMillimeters: localLengthMm ? parseFloat(localLengthMm) : null,
      lengthInches: localLengthInches ? parseFloat(localLengthInches) : null
    });
    rollingStockOverrides.control = control;
  }

  async function saveDccInterface(id: string) {
    const dccInterface = id === '' ? null : (id as DccInterface);
    await commands.updateRollingStockDcc({
      railwayModelId,
      rollingStockId: rollingStock.rollingStockId,
      control: localControl,
      dccInterface,
      lengthMillimeters: localLengthMm ? parseFloat(localLengthMm) : null,
      lengthInches: localLengthInches ? parseFloat(localLengthInches) : null
    });
    rollingStockOverrides.dccInterface = dccInterface;
  }

  async function saveLength(v: string) {
    const num = parseFloat(v);
    const isMetric = settingsState.settings.measureUnit === 'Metric';
    const lengthMillimeters = isMetric && !isNaN(num) && num > 0 ? num : null;
    const lengthInches = !isMetric && !isNaN(num) && num > 0 ? num : null;
    await commands.updateRollingStockDcc({
      railwayModelId,
      rollingStockId: rollingStock.rollingStockId,
      control: localControl,
      dccInterface: localDccInterface,
      lengthMillimeters,
      lengthInches
    });
    if (isMetric) rollingStockOverrides.lengthMm = num > 0 ? String(num) : '';
    else rollingStockOverrides.lengthInches = num > 0 ? String(num) : '';
  }

  // ── Save: all spec fields atomically ─────────────────────────────────────────
  async function saveAllSpecs() {
    await commands.updateRollingStockSpecifications({
      railwayModelId,
      rollingStockId: rollingStock.rollingStockId,
      seriesCode: localSeries || rollingStock.series || '',
      series: localPrototypeSeries,
      roadNumber: localRoadNumber || null,
      friendlyName: localFriendlyName,
      livery: localLivery || null,
      depot: localDepot || null,
      flywheelFitted: featureFlagToBool(localFlywheelFitted),
      sprungBuffers: featureFlagToBool(localSprungBuffers),
      bodyShell: localBodyShell || null,
      chassis: localChassis || null,
      interiorLights: localInteriorLights,
      lights: localLights,
      dccInterface: localDccInterface,
      control: localControl,
      couplingSocket: localCouplingSocket || null,
      closeCouplers: featureFlagToBool(localCloseCouplers),
      digitalShunting: featureFlagToBool(localDigitalShunting),
      isDummy: localIsDummy,
      minimumRadius
    });
  }

  // ── Tech spec save wrappers ────────────────────────────────────────────────────
  async function onSaveFlywheelFitted(v: 'YES' | 'NO' | null) {
    const prev = localFlywheelFitted;
    localFlywheelFitted = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localFlywheelFitted = prev;
      throw e;
    }
  }

  async function onSaveBodyShell(v: string | null) {
    const prev = localBodyShell;
    localBodyShell = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localBodyShell = prev;
      throw e;
    }
  }

  async function onSaveChassis(v: string | null) {
    const prev = localChassis;
    localChassis = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localChassis = prev;
      throw e;
    }
  }

  async function onSaveInteriorLights(v: 'YES' | 'NO' | null) {
    const prev = localInteriorLights;
    localInteriorLights = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localInteriorLights = prev;
      throw e;
    }
  }

  async function onSaveLights(v: 'YES' | 'NO' | null) {
    const prev = localLights;
    localLights = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localLights = prev;
      throw e;
    }
  }

  async function onSaveCouplingSocket(v: string | null) {
    const prev = localCouplingSocket;
    localCouplingSocket = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localCouplingSocket = prev;
      throw e;
    }
  }

  async function onSaveCloseCouplers(v: 'YES' | 'NO' | null) {
    const prev = localCloseCouplers;
    localCloseCouplers = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localCloseCouplers = prev;
      throw e;
    }
  }

  async function onSaveDigitalShunting(v: 'YES' | 'NO' | null) {
    const prev = localDigitalShunting;
    localDigitalShunting = v;
    try {
      await saveAllSpecs();
    } catch (e) {
      localDigitalShunting = prev;
      throw e;
    }
  }

  function onCouplerChange(id: string | null) {
    rollingStockOverrides.currentCouplerId = id;
  }
</script>

<div
  class="rounded-[8px] border border-layout-border bg-layout-surface transition-shadow hover:shadow-md"
>
  <!-- Card Header (Always Visible) -->
  <RollingStockCardHeader
    countryCode={rollingStock.countryCode}
    railwayName={rollingStock.railwayCompanyName ?? localSeries ?? ''}
    roadNumber={localRoadNumber}
    category={localCategory}
    subcategory={localSubcategory}
    {isExpanded}
    isCollapsible={true}
    {editable}
    onToggle={toggleExpand}
    onEditSpecs={() => {
      specsDrawerOpen = true;
    }}
  />

  <!-- Card Body (Expandable) -->
  {#if isExpanded}
    <div class="border-t border-layout-border p-4">
      {#if rollingStock.notes}
        <p class="mb-4 text-muted-foreground">{rollingStock.notes}</p>
      {/if}

      <!-- Identification Fields (Rows 1-2) -->
      <RollingStockIdentificationFields
        {canEdit}
        {localSeries}
        {localDepot}
        {localLivery}
        {localControl}
        {localDccInterface}
        {localCategory}
        displayLength={displayLength()}
        onSaveIdentification={saveIdentificationField}
        onSaveControl={saveControl}
        onSaveDccInterface={saveDccInterface}
        onSaveLength={saveLength}
        onSaveCategory={saveCategory}
        {localSubcategory}
        onSaveSubcategory={saveSubcategory}
        {onFieldActivate}
        {onFieldDeactivate}
      />

      <!-- Technical Specs (Rows 3-5) -->
      <div class="mt-4 border-t border-layout-border pt-4">
        <RollingStockTechnicalSpecs
          {canEdit}
          {rollingStock}
          {localFlywheelFitted}
          {localBodyShell}
          {localChassis}
          {localInteriorLights}
          {localLights}
          {localCouplingSocket}
          {localCloseCouplers}
          {localDigitalShunting}
          {onSaveFlywheelFitted}
          {onSaveBodyShell}
          {onSaveChassis}
          {onSaveInteriorLights}
          {onSaveLights}
          {onSaveCouplingSocket}
          {onSaveCloseCouplers}
          {onSaveDigitalShunting}
          {localCurrentCoupler}
          {onCouplerChange}
          {onFieldActivate}
          {onFieldDeactivate}
        />
      </div>

      <!-- Metadata Footer (Three-Column Pattern) -->
      <div
        class="-mx-4 mt-6 -mb-4 grid grid-cols-3 gap-4 rounded-b-[8px] border-t border-layout-border bg-layout-surface/50 p-4"
      >
        <div class="flex flex-col gap-1">
          <span class="text-[10px] font-medium tracking-wider text-muted-foreground uppercase"
            >{m.model_detail_control()}</span
          >
          <span class="font-mono text-xs text-foreground">
            {localControl === 'NO_DCC'
              ? '—'
              : (getControlOptions().find((o) => o.id === localControl)?.label ?? '—')}
          </span>
        </div>
        <div class="flex flex-col gap-1">
          <span class="text-[10px] font-medium tracking-wider text-muted-foreground uppercase"
            >{m.model_detail_interface()}</span
          >
          <span class="font-mono text-xs text-foreground">
            {DCC_INTERFACE_OPTIONS.find((o) => o.id === localDccInterface)?.label ?? '—'}
          </span>
        </div>
        <div class="flex flex-col gap-1">
          <span class="text-[10px] font-medium tracking-wider text-muted-foreground uppercase"
            >{m.model_detail_length()}</span
          >
          <span class="font-mono text-xs text-foreground">
            {displayLength() || '—'}
            {settingsState.settings.measureUnit === 'Metric' ? 'mm' : '"'}
          </span>
        </div>
      </div>
    </div>
  {/if}
</div>

{#if editable}
  <RollingStockSpecsDrawer
    open={specsDrawerOpen}
    {railwayModelId}
    rollingStockId={rollingStock.rollingStockId}
    ownedRollingStockId={rollingStock.id}
    currentCouplerId={rollingStock.currentCouplerId}
    onClose={() => {
      specsDrawerOpen = false;
    }}
  />
{/if}
