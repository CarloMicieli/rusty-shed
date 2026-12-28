<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import type { ManufacturerId } from '#lib/bindings.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { NewTrackProduct } from './TrackPurchaseOptions.svelte';
  import ProductFormFields from './ProductFormFields.svelte';
  import ProductDialogHeader from './ProductDialogHeader.svelte';
  import ProductActionFooter from './ProductActionFooter.svelte';
  import {
    emptyTrackProduct,
    toTrackProductArgs,
    trackProductErrors,
    type TrackProductErrors,
    type TrackProductForm
  } from '../utils/track-product-form';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';

  interface Props {
    open?: boolean;
    manufacturers: Array<{ id: ManufacturerId; name: string }>;
    onClose?: () => void;
    onProductCreated?: (productId: string) => void;
  }

  let { open = $bindable(false), manufacturers, onClose, onProductCreated }: Props = $props();

  const product = new NewTrackProduct();
  const submitting = $derived(product.isSaving);

  const form = createDrawerForm<TrackProductForm, TrackProductErrors>({
    initial: emptyTrackProduct,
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

  async function handleSubmit(e: Event) {
    e.preventDefault();
    if (submitting) return;
    form.touch();
    error = null;
    if (!form.isValid) {
      void focusFirstError(formElement);
      return;
    }
    const result = await product.save(toTrackProductArgs(form.values, localeState.activeLocale));
    if (!result.ok) {
      console.error('[Tracks] Failed to create the product:', result.error);
      error = `${m.track_product_toast_error()}: ${getErrorMessage(result.error)}`;
      return;
    }
    resetForm();
    onProductCreated?.(result.data);
  }

  $effect(() => {
    if (open) {
      document.body.style.overflow = 'hidden';
      return () => {
        document.body.style.overflow = '';
      };
    }
  });

  // The drawer behind listens on the window too: without this, Escape would also close it
  function handleEscape(e: KeyboardEvent) {
    if (!open || e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    handleClose();
  }
</script>

<svelte:window onkeydowncapture={handleEscape} />

<Dialog.Root bind:open={() => open, (next) => !next && handleClose()}>
  <Dialog.Content
    class="flex max-h-[calc(100dvh-2rem)] flex-col gap-0 overflow-hidden p-0 sm:max-w-2xl"
    showCloseButton={false}
  >
    <ProductDialogHeader onClose={handleClose} disabled={submitting} />
    <form
      bind:this={formElement}
      novalidate
      onsubmit={handleSubmit}
      class="space-y-8 overflow-y-auto p-4 md:p-8"
    >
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
        {error}
        {manufacturers}
      />
      <ProductActionFooter onCancel={handleClose} {submitting} />
    </form>
  </Dialog.Content>
</Dialog.Root>
