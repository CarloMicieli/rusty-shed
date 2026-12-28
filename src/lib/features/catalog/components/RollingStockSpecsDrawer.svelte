<script lang="ts">
  import Settings from '@lucide/svelte/icons/settings';
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';
  import type { RailwayModelId, RollingStockId, RollingStockView } from '#lib/bindings.ts';
  import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { flagToBoolean } from '../utils/feature-flag';
  import { RollingStockForm, type VehicleChanges } from '../RollingStockForm.svelte';
  import type { SpecsSection } from '../specs-sections';
  import RollingStockPrototypeSection from './RollingStockPrototypeSection.svelte';
  import RollingStockTechnicalFields from './RollingStockTechnicalFields.svelte';
  import {
    DrawerShell,
    DrawerHeader,
    DrawerFooter,
    DrawerLoadError
  } from '#lib/components/drawer/index.ts';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import {
    rollingStockSpecsSchema,
    type RollingStockSpecsFormData
  } from '#lib/schemas/rolling-stock-specs-form.ts';

  const prototypeLibrary = getPrototypeLibrary();
  const vehicleForm = new RollingStockForm();

  interface Props {
    /** Controls drawer visibility. */
    open: boolean;
    /** The parent railway model. */
    railwayModelId: RailwayModelId;
    /** The rolling stock unit to edit. */
    rollingStockId: RollingStockId;
    /** The owned rolling stock ID. */
    ownedRollingStockId: string;
    /** The currently installed coupler type ID, if any. */
    currentCouplerId?: string | null;
    /** The part to start from; the others stay folded. */
    section?: SpecsSection;
    /** When false, the coupler fitted by the user is left out (e.g. wishlist context). */
    showCouplerType?: boolean;
    /** Called after a successful save (to trigger parent refresh). */
    onSaved?: () => void;
    /** Called when the drawer requests to close. */
    onClose: () => void;
  }

  let {
    open,
    railwayModelId,
    rollingStockId,
    ownedRollingStockId,
    currentCouplerId = null,
    section = 'prototype',
    showCouplerType = true,
    onSaved,
    onClose
  }: Props = $props();

  // ── Form state ──────────────────────────────────────────────────────────────
  const emptyForm: RollingStockSpecsFormData = {
    prototypeId: '',
    liveryId: null,
    type: '',
    serviceLevel: '',
    friendlyName: '',
    roadNumber: '',
    depot: '',
    flywheelFitted: 'NOT_APPLICABLE',
    sprungBuffers: 'NOT_APPLICABLE',
    bodyShell: '',
    chassis: '',
    interiorLights: 'NOT_APPLICABLE',
    lights: 'NOT_APPLICABLE',
    dccInterface: '',
    control: '',
    couplingSocket: '',
    closeCouplers: 'NOT_APPLICABLE',
    digitalShunting: 'NOT_APPLICABLE',
    selectedCouplerTypeId: null,
    lengthMm: null,
    minimumRadius: null,
    isDummy: 'NOT_APPLICABLE'
  };

  const { form, errors, tainted, reset, isTainted, validateForm } =
    superForm<RollingStockSpecsFormData>(emptyForm, {
      SPA: true,
      dataType: 'json',
      validators: zod(rollingStockSpecsSchema)
    });
  let fieldsElement = $state<HTMLElement>();
  let originalForm = $state<RollingStockSpecsFormData>({ ...emptyForm });
  let isLoading = $state(false);
  let loadFailed = $state(false);
  /** The vehicle whose values are in the form: only that one can be saved */
  let loadedVehicleId = $state<string | null>(null);
  let latestLoad = 0;
  let isSaving = $state(false);
  let inlineError = $state<string | null>(null);
  let expandTechnical = $state(false);

  // ── Derived ─────────────────────────────────────────────────────────────────
  const hasChanges = $derived(isTainted($tainted));
  const category = $derived(prototypeLibrary.findPrototype($form.prototypeId)?.category ?? null);

  const filteredCouplers = $derived(
    $form.couplingSocket
      ? vehicleForm.couplers.filter((c) => c.compatible_socket === $form.couplingSocket)
      : // Without a socket nothing says that the fitted one is wrong
        vehicleForm.couplers.filter((c) => c.id === $form.selectedCouplerTypeId)
  );

  // Clear selected coupler when the socket changes and it's no longer compatible
  $effect(() => {
    if (
      $form.couplingSocket &&
      $form.selectedCouplerTypeId &&
      !filteredCouplers.some((c) => c.id === $form.selectedCouplerTypeId)
    ) {
      $form.selectedCouplerTypeId = null;
    }
  });

  // ── Option lists ────────────────────────────────────────────────────────────
  const bodyShellOptions = [
    { value: '', label: '—' },
    { value: 'PLASTIC', label: m.model_detail_chassis_plastic() },
    { value: 'METAL_DIE_CAST', label: m.model_detail_chassis_metal_die_cast() }
  ];

  const chassisOptions = [
    { value: '', label: '—' },
    { value: 'PLASTIC', label: m.model_detail_chassis_plastic() },
    { value: 'METAL_DIE_CAST', label: m.model_detail_chassis_metal_die_cast() }
  ];

  const controlOptions = [
    { value: 'DCC_READY', label: m.model_detail_control_dcc_ready() },
    { value: 'DCC_FITTED', label: m.model_detail_control_dcc_fitted() },
    { value: 'DCC_SOUND', label: m.model_detail_control_dcc_sound() },
    { value: 'NO_DCC', label: m.model_detail_control_analogue() }
  ];

  const dccInterfaceOptions = [
    { value: '', label: '—' },
    { value: 'NEM_651', label: 'NEM 651' },
    { value: 'NEM_652', label: 'NEM 652' },
    { value: 'NEM_654', label: 'NEM 654' },
    { value: 'PLUX_8', label: 'PLUX 8' },
    { value: 'PLUX_12', label: 'PLUX 12' },
    { value: 'PLUX_16', label: 'PLUX 16' },
    { value: 'PLUX_22', label: 'PLUX 22' },
    { value: 'NEXT_18', label: 'Next18' },
    { value: 'NEXT_18_S', label: 'Next18-S' },
    { value: 'MTC_21', label: 'MTC 21' },
    { value: 'WIRES', label: m.model_detail_coupler_wires() }
  ];

  const couplingSockeOptions = [
    { value: '', label: '—' },
    { value: 'NONE', label: m.model_detail_coupler_none() },
    { value: 'NEM_355', label: 'NEM 355' },
    { value: 'NEM_356', label: 'NEM 356' },
    { value: 'NEM_357', label: 'NEM 357' },
    { value: 'NEM_359', label: 'NEM 359' },
    { value: 'NEM_360', label: 'NEM 360' },
    { value: 'NEM_362', label: 'NEM 362' },
    { value: 'NEM_365', label: 'NEM 365' }
  ];

  // ── Data loading ─────────────────────────────────────────────────────────────
  function toFormState(view: RollingStockView): RollingStockSpecsFormData {
    const { technicalSpecifications: specs, ownValues } = view;
    return {
      prototypeId: view.prototypeId,
      liveryId: view.liveryId ?? null,
      type: ownValues.rollingStockType ?? '',
      serviceLevel: ownValues.serviceLevel ?? '',
      friendlyName: ownValues.friendlyName ?? '',
      roadNumber: view.roadNumber ?? '',
      depot: view.depot ?? '',
      flywheelFitted: specs?.flywheel_fitted ?? 'NOT_APPLICABLE',
      sprungBuffers: specs?.sprung_buffers ?? 'NOT_APPLICABLE',
      bodyShell: specs?.body_shell ?? '',
      chassis: specs?.chassis ?? '',
      interiorLights: specs?.interior_lights ?? 'NOT_APPLICABLE',
      lights: specs?.lights ?? 'NOT_APPLICABLE',
      dccInterface: view.dccInterface ?? '',
      control: view.control ?? '',
      couplingSocket: specs?.coupling?.socket ?? '',
      closeCouplers: specs?.coupling?.close_couplers ?? 'NOT_APPLICABLE',
      digitalShunting: specs?.coupling?.digital_shunting ?? 'NOT_APPLICABLE',
      selectedCouplerTypeId: currentCouplerId,
      lengthMm: view.lengthOverBuffer?.millimeters
        ? Number(view.lengthOverBuffer.millimeters)
        : null,
      minimumRadius: specs?.minimum_radius ? Number(specs.minimum_radius) : null,
      isDummy: view.isDummy ? 'YES' : 'NO'
    };
  }

  $effect(() => {
    if (!open) return;
    void loadData();
  });

  async function loadData() {
    // The drawer stays mounted between two vehicles, which these may change to during the load
    const vehicleId = rollingStockId;
    const load = ++latestLoad;

    reset({ data: { ...emptyForm } });
    originalForm = { ...emptyForm };
    loadedVehicleId = null;
    loadFailed = false;
    isLoading = true;
    inlineError = null;
    expandTechnical = false;
    const [vehicle, couplers] = await Promise.all([
      vehicleForm.loadVehicle(railwayModelId, vehicleId),
      vehicleForm.loadCouplers(),
      prototypeLibrary.load()
    ]);
    if (load !== latestLoad) return;

    isLoading = false;
    if (!vehicle.ok || !couplers.ok) {
      loadFailed = true;
      return;
    }
    if (!vehicle.data) {
      toaster.error(m.specs_drawer_error_load());
      onClose();
      return;
    }
    const data = toFormState(vehicle.data);
    reset({ data: { ...data } });
    originalForm = { ...data };
    loadedVehicleId = vehicleId;
    if (prototypeLibrary.error) inlineError = m.prototypes_error_load();
  }

  /** Whether the prototype, the livery or what differs from the prototype changed */
  function hasPrototypeChanges(): boolean {
    return (['prototypeId', 'liveryId', 'type', 'serviceLevel', 'friendlyName'] as const).some(
      (field) => $form[field] !== originalForm[field]
    );
  }

  // ── Save ────────────────────────────────────────────────────────────────────
  async function handleSave() {
    if (isSaving || loadedVehicleId !== rollingStockId) return;
    isSaving = true;
    inlineError = null;
    const { valid } = await validateForm({ update: true });
    if (!valid) {
      isSaving = false;
      void focusFirstError(fieldsElement);
      return;
    }
    const result = await vehicleForm.save(railwayModelId, rollingStockId, changes());
    isSaving = false;
    if (!result.ok) {
      inlineError = m.specs_drawer_save_error();
      return;
    }
    toaster.success(m.specs_drawer_save_success());
    reset({ data: { ...$form } });
    originalForm = { ...$form };
    onSaved?.();
    onClose();
  }

  function changes(): VehicleChanges {
    return {
      prototype: hasPrototypeChanges()
        ? {
            prototypeId: $form.prototypeId,
            liveryId: $form.liveryId,
            rollingStockType: $form.type || null,
            serviceLevel: $form.serviceLevel || null,
            friendlyName: $form.friendlyName.trim() || null
          }
        : undefined,
      specifications: {
        roadNumber: $form.roadNumber || null,
        depot: $form.depot || null,
        flywheelFitted: flagToBoolean($form.flywheelFitted),
        sprungBuffers: flagToBoolean($form.sprungBuffers),
        bodyShell: $form.bodyShell || null,
        chassis: $form.chassis || null,
        interiorLights: $form.interiorLights === 'NOT_APPLICABLE' ? null : $form.interiorLights,
        lights: $form.lights === 'NOT_APPLICABLE' ? null : $form.lights,
        dccInterface: $form.dccInterface || null,
        control: $form.control || null,
        couplingSocket: $form.couplingSocket || null,
        closeCouplers: flagToBoolean($form.closeCouplers),
        digitalShunting: flagToBoolean($form.digitalShunting),
        isDummy: flagToBoolean($form.isDummy),
        minimumRadius: $form.minimumRadius
      },
      coupler:
        $form.selectedCouplerTypeId !== originalForm.selectedCouplerTypeId
          ? { ownedRollingStockId, couplerTypeId: $form.selectedCouplerTypeId }
          : undefined,
      length: $form.lengthMm !== originalForm.lengthMm ? { millimeters: $form.lengthMm } : undefined
    };
  }
</script>

<DrawerShell
  {open}
  {onClose}
  size="xl"
  {hasChanges}
  labelledby="rs-specs-title"
  error={inlineError}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="rs-specs-title"
      title={m.specs_drawer_title()}
      subtitle={m.specs_drawer_subtitle()}
      icon={Settings}
      onClose={requestClose}
    />
  {/snippet}

  {#if isLoading}
    <div class="flex h-32 items-center justify-center">
      <div
        class="h-6 w-6 animate-spin rounded-full border-2 border-amber-400 border-t-transparent"
      ></div>
    </div>
  {:else if loadFailed}
    <DrawerLoadError message={m.specs_drawer_error_load()} onRetry={() => void loadData()} />
  {:else}
    <div bind:this={fieldsElement} class="space-y-3">
      <RollingStockPrototypeSection
        bind:prototypeId={$form.prototypeId}
        bind:liveryId={$form.liveryId}
        bind:type={$form.type}
        bind:serviceLevel={$form.serviceLevel}
        bind:friendlyName={$form.friendlyName}
        bind:roadNumber={$form.roadNumber}
        bind:depot={$form.depot}
        onPrototypeSelect={() => (expandTechnical = true)}
        disabled={isSaving}
      />

      <RollingStockTechnicalFields
        bind:flywheelFitted={$form.flywheelFitted}
        bind:sprungBuffers={$form.sprungBuffers}
        bind:bodyShell={$form.bodyShell}
        bind:chassis={$form.chassis}
        bind:interiorLights={$form.interiorLights}
        bind:lights={$form.lights}
        bind:dccInterface={$form.dccInterface}
        bind:control={$form.control}
        bind:couplingSocket={$form.couplingSocket}
        bind:closeCouplers={$form.closeCouplers}
        bind:digitalShunting={$form.digitalShunting}
        bind:isDummy={$form.isDummy}
        bind:lengthMm={$form.lengthMm}
        lengthErrors={$errors.lengthMm}
        bind:minimumRadius={$form.minimumRadius}
        radiusErrors={$errors.minimumRadius}
        {category}
        {bodyShellOptions}
        {chassisOptions}
        {controlOptions}
        {dccInterfaceOptions}
        {couplingSockeOptions}
        bind:selectedCouplerTypeId={$form.selectedCouplerTypeId}
        {showCouplerType}
        {filteredCouplers}
        {expandTechnical}
        {section}
      />
    </div>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.specs_drawer_cancel()}
      submitLabel={m.specs_drawer_save()}
      onCancel={requestClose}
      onSubmit={handleSave}
      submitting={isSaving}
      {isLoading}
      disabled={!$form.prototypeId || loadedVehicleId !== rollingStockId}
    />
  {/snippet}
</DrawerShell>
