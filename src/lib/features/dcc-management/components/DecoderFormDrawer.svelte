<script lang="ts">
  /** Adds a decoder that is not in the list. Mount it to open it. */
  import { onMount, untrack } from 'svelte';
  import Cpu from '@lucide/svelte/icons/cpu';
  import type { DccInterface, DecoderType, DigitalProtocol } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import DrawerLoadError from '#lib/components/drawer/DrawerLoadError.svelte';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { PurchaseLoadingState } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    decoderFormErrors,
    toNewDecoderArgs,
    type DecoderForm,
    type DecoderFormErrors
  } from '#lib/schemas/decoder-form.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { manufacturerOptions } from '#lib/utils/favourite-options.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getDccInterfaceOptions } from '#lib/utils/vehicle-options.ts';
  import { DecoderEditor } from './DecoderFormState.svelte';
  import { decoderTypeOptions, PROTOCOL_OPTIONS } from '../utils/digital-vehicles';

  interface Props {
    /** The socket of the vehicle it is for */
    socket?: DccInterface | null;
    /** Leaves out the decoders for functions only, which don't drive a vehicle */
    isForVehicle?: boolean;
    onClose: () => void;
    onSaved: (id: string) => void;
  }

  const { socket = null, isForVehicle = false, onClose, onSaved }: Props = $props();

  const editor = new DecoderEditor();
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();

  const form = createDrawerForm<DecoderForm, DecoderFormErrors>({
    initial: () => ({
      manufacturerId: '',
      productCode: '',
      decoderType: 'PLAIN',
      protocol: 'DCC',
      decoderInterface: untrack(() => socket) ?? ''
    }),
    validate: decoderFormErrors
  });
  const types = $derived(
    decoderTypeOptions().filter(({ value }) => !isForVehicle || value !== 'FUNCTION')
  );
  const interfaces = getDccInterfaceOptions()
    .filter(({ id }) => id !== '')
    .map(({ id, label }) => ({ value: id, label }));

  onMount(() => void editor.load());

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving || editor.isLoading || editor.hasFailed) return;
    form.touch();
    error = null;
    const args = toNewDecoderArgs(form.values);
    if (!form.isValid || !args) {
      void focusFirstError(formElement);
      return;
    }
    isSaving = true;
    const result = await editor.create(args);
    isSaving = false;
    if (result.ok) onSaved(result.data);
    else error = getErrorMessage(result.error);
  }
</script>

<DrawerShell
  open
  onClose={() => !isSaving && onClose()}
  size="md"
  hasChanges={form.isDirty}
  labelledby="decoder-form-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="decoder-form-title"
      title={m.decoder_create()}
      subtitle={m.decoder_create_hint()}
      icon={Cpu}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  {#if editor.isLoading}
    <PurchaseLoadingState />
  {:else if editor.hasFailed}
    <DrawerLoadError onRetry={() => void editor.load()} />
  {:else}
    <form bind:this={formElement} class="space-y-5" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <FormSelect
        id="decoder-form-manufacturer"
        label={m.scenery_manufacturer()}
        options={manufacturerOptions(editor.manufacturers)}
        bind:value={form.values.manufacturerId}
        placeholder={m.wishlist_modal_manufacturer_placeholder()}
        error={form.errors.manufacturerId}
        disabled={isSaving}
        isSearchable
        required
      />
      <FormInput
        id="decoder-form-code"
        label={m.scenery_product_code()}
        maxLength={100}
        bind:value={form.values.productCode}
        error={form.errors.productCode}
        disabled={isSaving}
        required
      />
      <div class="grid gap-4 sm:grid-cols-2">
        <FormSelect
          id="decoder-form-type"
          label={m.decoder_type()}
          options={types}
          bind:value={
            () => form.values.decoderType, (type) => (form.values.decoderType = type as DecoderType)
          }
          disabled={isSaving}
          required
        />
        <FormSelect
          id="decoder-form-protocol"
          label={m.decoder_protocol()}
          options={[...PROTOCOL_OPTIONS]}
          bind:value={
            () => form.values.protocol,
            (protocol) => (form.values.protocol = protocol as DigitalProtocol)
          }
          disabled={isSaving}
          required
        />
      </div>
      <FormSelect
        id="decoder-form-interface"
        label={m.decoder_interface()}
        options={interfaces}
        bind:value={
          () => form.values.decoderInterface,
          (value) => (form.values.decoderInterface = value as DccInterface)
        }
        placeholder={m.form_new_model_select_placeholder()}
        hint={m.decoder_interface_hint()}
        error={form.errors.decoderInterface}
        disabled={isSaving}
        required
      />
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSaving}
      disabled={editor.isLoading || editor.hasFailed}
    />
  {/snippet}
</DrawerShell>
