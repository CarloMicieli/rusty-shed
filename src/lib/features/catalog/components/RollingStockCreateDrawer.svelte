<script lang="ts">
  import Train from '@lucide/svelte/icons/train';
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';
  import type {
    FeatureFlag,
    PrototypeView,
    RailwayModelId,
    RollingStockId
  } from '#lib/bindings.ts';
  import { onMount, tick, untrack } from 'svelte';
  import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import { RollingStockForm } from '../RollingStockForm.svelte';
  import RollingStockPrototypeSection from './RollingStockPrototypeSection.svelte';
  import RollingStockTechnicalFields from './RollingStockTechnicalFields.svelte';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { getDccInterfaceOptions, getControlOptions } from '#lib/utils/vehicle-options.ts';
  import { superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import {
    rollingStockCreateSchema,
    type RollingStockCreateFormData
  } from '#lib/schemas/rolling-stock-form.ts';

  const prototypeLibrary = getPrototypeLibrary();
  const vehicleForm = new RollingStockForm();

  interface Props {
    /** Controls drawer visibility. */
    open: boolean;
    /** The parent railway model. */
    railwayModelId: RailwayModelId;
    /** Called after a successful creation with the new rolling stock id. */
    onCreated?: (id: RollingStockId) => void;
    /** Called when the drawer requests to close. */
    onClose: () => void;
    /**
     * When false, the Coupler Type selector is hidden.
     * Set to false in wishlist context where no owned rolling stock exists yet.
     */
    showCouplerType?: boolean;
  }

  let { open, railwayModelId, onCreated, onClose, showCouplerType = true }: Props = $props();

  function getInitialData(): RollingStockCreateFormData {
    return {
      prototypeId: '',
      liveryId: null,
      type: '',
      serviceLevel: '',
      friendlyName: '',
      roadNumber: '',
      depot: '',
      control: '',
      dccInterface: '',
      couplingSocket: '',
      closeCouplers: 'NOT_APPLICABLE',
      flywheelFitted: 'NOT_APPLICABLE',
      sprungBuffers: 'NOT_APPLICABLE',
      bodyShell: '',
      chassis: '',
      interiorLights: 'NOT_APPLICABLE',
      lights: 'NOT_APPLICABLE',
      digitalShunting: 'NOT_APPLICABLE',
      lengthMm: null,
      minimumRadius: null,
      selectedCouplerTypeId: null,
      isDummy: 'NOT_APPLICABLE'
    };
  }

  let isSaving = $state(false);
  let inlineError = $state<string | null>(null);
  let expandTechnical = $state(false);
  /** Whether the next submit keeps the drawer open for another vehicle */
  let addsAnother = false;

  const { form, errors, tainted, reset, isTainted, validateForm } = superForm(getInitialData(), {
    SPA: true,
    dataType: 'json',
    validators: zod(rollingStockCreateSchema)
  });

  const hasChanges = $derived(isTainted($tainted));

  onMount(() => void vehicleForm.loadCouplers());

  // ── Reset form when drawer opens ────────────────────────────────────────────
  $effect.pre(() => {
    if (open) {
      reset({ data: getInitialData() });
      untrack(() => void prototypeLibrary.load());
      inlineError = null;
      expandTechnical = false;
    }
  });

  // ── Derived state ────────────────────────────────────────────────────────────
  const category = $derived(prototypeLibrary.findPrototype($form.prototypeId)?.category ?? null);

  const filteredCouplers = $derived(
    $form.couplingSocket
      ? vehicleForm.couplers.filter((c) => c.compatible_socket === $form.couplingSocket)
      : []
  );

  // Clear coupler type when socket changes and it's no longer compatible
  $effect(() => {
    const coupler = $form.selectedCouplerTypeId;
    const valid = filteredCouplers.some((c) => c.id === coupler);
    if (coupler && !valid) {
      untrack(() => {
        $form.selectedCouplerTypeId = null;
      });
    }
  });

  // ── Option lists ─────────────────────────────────────────────────────────────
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

  const couplingSocketOptions = [
    { value: '', label: '—' },
    { value: 'NONE', label: m.model_detail_coupler_none() },
    { value: 'NEM_355', label: 'NEM 355' },
    { value: 'NEM_356', label: 'NEM 356' },
    { value: 'NEM_357', label: 'NEM 357' },
    { value: 'NEM_359', label: 'NEM 359' },
    { value: 'NEM_360', label: 'NEM 360' },
    { value: 'NEM_362', label: 'NEM 362' },
    { value: 'NEM_365', label: 'NEM 365' }
  ] as const;

  const dccInterfaceOptions = [
    { value: '', label: '—' },
    ...getDccInterfaceOptions()
      .filter((o) => o.id !== '')
      .map((o) => ({
        value: o.id,
        label: o.label
      }))
  ] as const;

  const controlOptions = [
    { value: '', label: '—' },
    ...getControlOptions()
      .filter((o) => o.id !== '')
      .map((o) => ({ value: o.id, label: o.label }))
  ] as const;

  // ── Prototype autofill ────────────────────────────────────────────────────────
  function handlePrototypeSelect(prototype: PrototypeView) {
    $form.isDummy = prototype.defaultIsDummy ? 'YES' : 'NO';
    expandTechnical = true;
  }

  function yesNo(flag: FeatureFlag): FeatureFlag | null {
    return flag === 'NOT_APPLICABLE' ? null : flag;
  }

  // ── Save ─────────────────────────────────────────────────────────────────────
  async function handleSubmit() {
    const staysOpen = addsAnother;
    addsAnother = false;
    if (isSaving) return;
    isSaving = true;
    inlineError = null;
    const { valid } = await validateForm({ update: true });
    const isSaved = valid && (await save());
    isSaving = false;
    if (!isSaved) return;
    if (staysOpen) await startAnother();
    else onClose();
  }

  /** The vehicles of a set are often the same but for the road number */
  async function startAnother() {
    // With `data` the fields would still count as changed
    reset({ newState: { ...$form, roadNumber: '' } });
    await tick();
    document.getElementById('proto-road-number')?.focus();
  }

  /** Returns whether the vehicle is stored */
  async function save(): Promise<boolean> {
    const result = await vehicleForm.add(
      {
        railwayModelId,
        rollingStock: {
          prototype: { kind: 'existing', id: $form.prototypeId },
          livery: $form.liveryId ? { kind: 'existing', id: $form.liveryId } : null,
          rollingStockType: $form.type || null,
          serviceLevel: $form.serviceLevel || null,
          friendlyName: $form.friendlyName.trim() || null,
          roadNumber: $form.roadNumber || null,
          depot: $form.depot || null,
          isDummy: $form.isDummy === 'YES',
          control: $form.control || null,
          dccInterface: $form.dccInterface || null,
          lengthOverBuffers:
            $form.lengthMm === null ? null : { millimeters: String($form.lengthMm), inches: null },
          technicalSpecifications: {
            minimum_radius: $form.minimumRadius === null ? null : String($form.minimumRadius),
            flywheel_fitted: yesNo($form.flywheelFitted),
            sprung_buffers: yesNo($form.sprungBuffers),
            body_shell: $form.bodyShell || null,
            chassis: $form.chassis || null,
            interior_lights: yesNo($form.interiorLights),
            lights: yesNo($form.lights),
            coupling: $form.couplingSocket
              ? {
                  socket: $form.couplingSocket,
                  close_couplers: yesNo($form.closeCouplers),
                  digital_shunting: yesNo($form.digitalShunting)
                }
              : null
          }
        }
      },
      $form.selectedCouplerTypeId
    );
    if (!result.ok) {
      inlineError = m.rolling_stock_create_error();
      return false;
    }
    // Without its coupler the rolling stock is stored too: submitting again would add it twice
    if (result.data.isCouplerSaved) toaster.success(m.rolling_stock_create_success());
    else toaster.error(m.rolling_stock_create_coupler_error());
    onCreated?.(result.data.rollingStockId);
    return true;
  }
</script>

<DrawerShell
  {open}
  {onClose}
  {hasChanges}
  labelledby="rs-create-title"
  error={inlineError ?? (prototypeLibrary.error ? m.prototypes_error_load() : null)}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="rs-create-title"
      title={m.rolling_stock_create_drawer_title()}
      subtitle={m.rolling_stock_create_drawer_subtitle()}
      icon={Train}
      onClose={requestClose}
    />
  {/snippet}

  <DrawerForm class="contents" onSubmit={handleSubmit}>
    <div class="space-y-3">
      <RollingStockPrototypeSection
        bind:prototypeId={$form.prototypeId}
        prototypeError={$errors.prototypeId?.[0]}
        bind:liveryId={$form.liveryId}
        bind:type={$form.type}
        bind:serviceLevel={$form.serviceLevel}
        bind:friendlyName={$form.friendlyName}
        bind:roadNumber={$form.roadNumber}
        bind:depot={$form.depot}
        onPrototypeSelect={handlePrototypeSelect}
        disabled={isSaving}
      />

      <!-- Technical Specifications -->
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
        {bodyShellOptions}
        {chassisOptions}
        controlOptions={[...controlOptions]}
        dccInterfaceOptions={[...dccInterfaceOptions]}
        couplingSockeOptions={[...couplingSocketOptions]}
        {filteredCouplers}
        bind:selectedCouplerTypeId={$form.selectedCouplerTypeId}
        {expandTechnical}
        {category}
        {showCouplerType}
      />
    </div>
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.specs_drawer_cancel()}
      submitLabel={m.specs_drawer_save()}
      alternative={{
        label: m.rolling_stock_create_save_another(),
        onChoose: () => (addsAnother = true)
      }}
      onCancel={requestClose}
      submitting={isSaving}
    />
  {/snippet}
</DrawerShell>
