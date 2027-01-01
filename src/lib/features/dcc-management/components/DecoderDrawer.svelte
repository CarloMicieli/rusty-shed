<script lang="ts">
  import { onMount } from 'svelte';
  import Cpu from '@lucide/svelte/icons/cpu';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import { Button } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    decoderInstallSchema,
    factoryDecoderSchema,
    withOptionalAddress,
    type DecoderInstallFormData
  } from '#lib/schemas/decoder-install-form.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import type { DccManagementState } from '../DccManagementState.svelte';
  import type { NamedDecoder } from '../services/DccService';
  import { decoderLabel, findAddressOwner, interfaceLabel } from '../utils/digital-vehicles';
  import type { DigitalVehicle } from '../utils/digital-vehicles';

  import DecoderFormDrawer from './DecoderFormDrawer.svelte';
  import DecoderPurchaseDrawer from './DecoderPurchaseDrawer.svelte';

  interface Props {
    roster: DccManagementState;
    /** The vehicle to set up, or null to choose one here */
    vehicle: DigitalVehicle | null;
    onClose: () => void;
    /** Opens the form for a purchase, in place of this one */
    onRecordPurchase: () => void;
  }

  const { roster, vehicle, onClose, onRecordPurchase }: Props = $props();

  type FormValues = { [K in keyof DecoderInstallFormData]: DecoderInstallFormData[K] | null };

  let decoders = $state.raw<NamedDecoder[]>([]);
  let isLoading = $state(true);
  let loadFailed = $state(false);
  let isSubmitting = $state(false);
  let isCreating = $state(false);
  /** The decoder that was just added, while its purchase is being recorded */
  let decoderToBuy = $state<string | null>(null);
  let error = $state<string | null>(null);

  const isEdit = $derived(vehicle !== null && vehicle.address !== null);
  const title = $derived.by(() => {
    if (isEdit) return m.dcc_management_edit();
    // The vehicle already has a decoder: only its address is missing
    return vehicle && (vehicle.decoderId !== null || !vehicle.usesStock)
      ? m.dcc_management_set_address()
      : m.dcc_management_install_decoder();
  });

  const form = createDrawerForm({
    initial: (): FormValues => ({
      vehicleId: vehicle?.id ?? null,
      decoderId: vehicle?.decoderId ?? null,
      address: vehicle?.address ?? null
    }),
    validate: (values) => {
      const schema =
        findVehicle(values.vehicleId)?.usesStock === false
          ? factoryDecoderSchema
          : decoderInstallSchema;
      const result = isEdit
        ? withOptionalAddress(schema).safeParse(values)
        : schema.safeParse(values);
      const issues = result.error?.issues ?? [];
      const messageFor = (field: keyof FormValues) =>
        issues.find((issue) => issue.path[0] === field)?.message;
      return {
        vehicleId: messageFor('vehicleId'),
        decoderId: messageFor('decoderId'),
        address: messageFor('address')
      };
    }
  });

  const selectedVehicle = $derived(findVehicle(form.values.vehicleId));
  const addressOwner = $derived(
    findAddressOwner(roster.vehicles, form.values.address, form.values.vehicleId)
  );
  // Shown while typing, unlike the other errors, as the next step is to try another number
  const addressError = $derived(
    addressOwner
      ? m.dcc_management_address_in_use({
          address: String(addressOwner.address),
          vehicle: addressOwner.title
        })
      : form.errors.address
  );

  const vehicleOptions = $derived(
    roster.candidates.map((other) => ({ value: other.id, label: vehicleLabel(other) }))
  );
  const usesStock = $derived(selectedVehicle?.usesStock ?? true);
  const hasStock = $derived(decoders.some(({ id }) => roster.availableUnits(id) > 0));
  // Decoders in stock that fit the socket. One that came with the model can be any of those
  // that fit, or any at all when none does.
  const decoderOptions = $derived.by(() => {
    const socket = selectedVehicle?.dccInterface ?? null;
    const fits = decoders.some((decoder) => decoder.decoderInterface === socket);
    return decoders
      .filter((decoder) => {
        if (decoder.id === vehicle?.decoderId) return true;
        const isFit = decoder.decoderInterface === socket;
        return usesStock
          ? (socket === null || isFit) && roster.availableUnits(decoder.id) > 0
          : !fits || isFit;
      })
      .map((decoder) => ({
        value: decoder.id,
        label: [
          decoderLabel(decoder.manufacturer, decoder.productCode, decoder.decoderType),
          interfaceLabel(decoder.decoderInterface),
          usesStock &&
            decoder.id !== vehicle?.decoderId &&
            m.decoder_stock_units_available({ count: roster.availableUnits(decoder.id) })
        ]
          .filter(Boolean)
          .join(' · ')
      }));
  });

  function findVehicle(id: string | null): DigitalVehicle | null {
    return vehicle ?? roster.candidates.find((other) => other.id === id) ?? null;
  }

  function vehicleLabel(other: DigitalVehicle): string {
    return [other.title, other.company].filter(Boolean).join(' · ');
  }

  function selectVehicle(id: string) {
    form.values.vehicleId = id;
    // The decoder may not fit the socket of the new vehicle
    if (!decoderOptions.some((option) => option.value === form.values.decoderId)) {
      form.values.decoderId = null;
    }
  }

  onMount(() => void loadDecoders());

  async function loadDecoders() {
    isLoading = true;
    const result = await roster.loadDecoders();
    isLoading = false;
    loadFailed = !result.ok;
    // The ones for functions only don't drive a vehicle
    if (result.ok) decoders = result.data.filter(({ decoderType }) => decoderType !== 'FUNCTION');
  }

  async function handleDecoderCreated(id: string) {
    isCreating = false;
    await loadDecoders();
    // A decoder that didn't come with the vehicle has to be bought before it can be installed
    if (usesStock) decoderToBuy = id;
    else choose(id);
  }

  /** Chooses the decoder, unless it doesn't fit the vehicle */
  function choose(id: string) {
    if (decoderOptions.some(({ value }) => value === id)) form.values.decoderId = id;
  }

  async function handleSubmit() {
    if (isSubmitting || isLoading || loadFailed) return;
    form.touch();
    const { decoderId, address } = form.values;
    if (!form.isValid || addressOwner || !selectedVehicle) return;

    isSubmitting = true;
    error = null;
    const result = await roster.save(selectedVehicle, { decoderId, address });
    isSubmitting = false;
    if (!result.ok) {
      error = getErrorMessage(result.error);
      return;
    }
    const installed =
      decoderId && !vehicle?.decoderId
        ? m.dcc_management_success_installed()
        : m.dcc_management_success_address();
    toaster.success({
      title: isEdit ? m.dcc_management_success_updated() : installed,
      duration: 3000
    });
    onClose();
  }
</script>

{#snippet FieldError(id: string, message: string | undefined)}
  {#if message}<p {id} class="text-xs text-destructive">{message}</p>{/if}
{/snippet}

<DrawerShell
  open
  {onClose}
  size="md"
  hasChanges={form.isDirty}
  labelledby="decoder-drawer-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="decoder-drawer-title"
      {title}
      subtitle={vehicle ? vehicleLabel(vehicle) : m.dcc_management_title()}
      icon={Cpu}
      onClose={requestClose}
    />
  {/snippet}

  <DrawerForm
    class="space-y-6"
    onSubmit={handleSubmit}
    hasFailed={loadFailed}
    onRetry={() => void loadDecoders()}
  >
    {#if !vehicle}
      <div class="space-y-1">
        <label for="decoder-vehicle" class="text-[10px] font-bold text-muted-foreground uppercase">
          {m.depot_vehicle()} *
        </label>
        <SearchableSelect
          id="decoder-vehicle"
          options={vehicleOptions}
          value={form.values.vehicleId ?? ''}
          placeholder={m.form_new_model_select_placeholder()}
          onSelect={selectVehicle}
          aria-invalid={form.errors.vehicleId ? 'true' : undefined}
          aria-describedby={form.errors.vehicleId ? 'decoder-vehicle-error' : undefined}
        />
        {@render FieldError('decoder-vehicle-error', form.errors.vehicleId)}
      </div>
    {/if}

    <div class="space-y-1">
      <FormSelect
        id="decoder-model"
        label={m.dcc_management_decoder_label()}
        options={decoderOptions}
        bind:value={() => form.values.decoderId ?? '', (id) => (form.values.decoderId = id || null)}
        placeholder={isLoading ? m.app_loading() : m.form_new_model_select_placeholder()}
        emptyOption={usesStock
          ? undefined
          : { value: '', label: m.dcc_management_decoder_unknown() }}
        hint={usesStock ? undefined : m.dcc_management_decoder_unknown_hint()}
        error={form.errors.decoderId}
        disabled={isLoading}
        isSearchable
        required={usesStock}
        onQuickAdd={() => (isCreating = true)}
        quickAddLabel={m.decoder_create()}
      />
      {#if !isLoading && usesStock && decoderOptions.length === 0}
        <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
          <p class="text-sm text-muted-foreground">
            {hasStock ? m.dcc_management_no_decoder_available() : m.decoder_stock_empty()}
          </p>
          <Button type="button" variant="outline" class="h-11 md:h-9" onclick={onRecordPurchase}>
            {m.decoder_purchase_record()}
          </Button>
        </div>
      {/if}
    </div>

    <FormInput
      id="decoder-address"
      label={m.dcc_management_address_label()}
      type="number"
      min="1"
      max="9999"
      placeholder={m.dcc_management_address_range_hint()}
      value={form.values.address}
      oninput={(event) => {
        const number = event.currentTarget.valueAsNumber;
        form.values.address = Number.isNaN(number) ? null : number;
      }}
      error={addressError}
      required={!isEdit}
      aria-describedby={isEdit ? 'decoder-address-hint' : undefined}
    />
    {#if isEdit}
      <p id="decoder-address-hint" class="-mt-5 text-xs text-muted-foreground">
        {m.dcc_management_address_clear_hint()}
      </p>
    {/if}
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.action_cancel()}
      submitLabel={m.dcc_management_save()}
      onCancel={requestClose}
      submitting={isSubmitting}
      {isLoading}
      disabled={loadFailed}
    />
  {/snippet}
</DrawerShell>

{#if isCreating}
  <DecoderFormDrawer
    socket={selectedVehicle?.dccInterface}
    isForVehicle
    onClose={() => (isCreating = false)}
    onSaved={(id) => void handleDecoderCreated(id)}
  />
{/if}

{#if decoderToBuy}
  {const decoderId = $derived(decoderToBuy)}
  <DecoderPurchaseDrawer
    {roster}
    purchase={null}
    {decoderId}
    onClose={() => (decoderToBuy = null)}
    onSaved={() => choose(decoderId)}
  />
{/if}
