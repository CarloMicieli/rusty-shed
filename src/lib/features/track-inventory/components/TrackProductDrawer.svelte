<script lang="ts">
  import { type ManufacturerChoice } from '#lib/utils/favourite-options.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import Package from '@lucide/svelte/icons/package';
  import type { TrackProductView, UpdateTrackProductArgs } from '#lib/bindings.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { NewTrackProduct } from './TrackPurchaseOptions.svelte';
  import ProductFormFields from './ProductFormFields.svelte';
  import {
    emptyTrackProduct,
    toTrackProductArgs,
    toUpdateTrackProductArgs,
    trackProductErrors,
    trackProductForm,
    type TrackProductErrors,
    type TrackProductForm
  } from '../utils/track-product-form';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';

  interface TrackProductEdit {
    product: TrackProductView;
    onUpdate: (args: UpdateTrackProductArgs) => Promise<SafeResult<unknown>>;
  }

  interface Props {
    open?: boolean;
    manufacturers: ManufacturerChoice[];
    onClose?: () => void;
    /** Edits a product instead of adding one. Mount the drawer again for another product. */
    edit?: TrackProductEdit;
    onSaved?: (productId: string) => void;
  }

  let { open = $bindable(false), manufacturers, onClose, edit, onSaved }: Props = $props();

  const newProduct = new NewTrackProduct();
  let isUpdating = $state(false);
  const submitting = $derived(isUpdating || newProduct.isSaving);

  const form = createDrawerForm<TrackProductForm, TrackProductErrors>({
    initial: () => (edit ? trackProductForm(edit.product) : emptyTrackProduct()),
    validate: trackProductErrors
  });
  let formElement = $state<HTMLFormElement>();
  let error = $state<string | null>(null);

  function handleClose() {
    if (submitting) return;
    open = false;
    resetForm();
    onClose?.();
  }

  function resetForm() {
    form.reset();
    error = null;
  }

  /** Returns the id of the product */
  async function save(): Promise<SafeResult<string>> {
    const lang = localeState.activeLocale;
    if (!edit) return newProduct.save(toTrackProductArgs(form.values, lang));
    const { product, onUpdate } = edit;
    isUpdating = true;
    const result = await onUpdate(toUpdateTrackProductArgs(form.values, product, lang));
    isUpdating = false;
    return result.ok ? { ok: true, data: product.track_id } : result;
  }

  async function handleSubmit(e?: SubmitEvent) {
    e?.preventDefault();
    if (submitting) return;
    form.touch();
    error = null;
    if (!form.isValid) {
      void focusFirstError(formElement);
      return;
    }
    const result = await save();
    if (!result.ok) {
      const failure = edit ? m.track_product_update_failed() : m.track_product_toast_error();
      error = `${failure}: ${getErrorMessage(result.error)}`;
      return;
    }
    resetForm();
    onSaved?.(result.data);
  }
</script>

<DrawerShell
  {open}
  onClose={handleClose}
  hasChanges={form.isDirty}
  labelledby="track-product-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="track-product-title"
      title={edit ? m.track_product_edit_title() : m.track_product_dialog_title()}
      icon={Package}
      onClose={requestClose}
      disabled={submitting}
    />
  {/snippet}

  <form bind:this={formElement} novalidate onsubmit={handleSubmit} class="space-y-6">
    <!-- Lets Enter submit the form, as the footer is outside of it -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
    {#if edit}
      <p class="text-sm text-muted-foreground">{m.track_product_edit_hint()}</p>
    {/if}
    <ProductFormFields
      bind:manufacturerId={form.values.manufacturerId}
      bind:productCode={form.values.productCode}
      bind:description={form.values.description}
      bind:trackType={form.values.trackType}
      bind:trackCode={form.values.trackCode}
      bind:withRoadbed={form.values.withRoadbed}
      bind:length={form.values.length}
      bind:radius={form.values.radius}
      errors={form.errors}
      {submitting}
      {manufacturers}
    />
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={edit ? m.common_save() : m.track_product_submit()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      {submitting}
    />
  {/snippet}
</DrawerShell>
