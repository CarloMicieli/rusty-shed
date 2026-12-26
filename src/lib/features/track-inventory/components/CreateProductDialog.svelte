<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import type { ManufacturerId, TrackType, TrackCode } from '#lib/bindings.ts';
  import { getTrackInventoryContext } from '../services/TrackInventoryService.svelte';
  import ProductFormFields from './ProductFormFields.svelte';
  import ProductDialogHeader from './ProductDialogHeader.svelte';
  import ProductActionFooter from './ProductActionFooter.svelte';
  import { localeState } from '#lib/stores/locale.svelte.ts';

  interface Props {
    open?: boolean;
    manufacturers: Array<{ id: ManufacturerId; name: string }>;
    onClose?: () => void;
    onProductCreated?: (productId: string) => void;
  }

  let { open = $bindable(false), manufacturers, onClose, onProductCreated }: Props = $props();

  const service = getTrackInventoryContext();

  let manufacturerId = $state<string>('');
  let productCode = $state('');
  let description = $state('');
  let trackType = $state<TrackType>('STRAIGHT');
  let trackCode = $state<TrackCode>('CODE_83');
  let withRoadbed = $state(false);
  let length = $state('');
  let radius = $state('');
  let submitting = $state(false);
  let error = $state<string | null>(null);

  function handleClose() {
    if (submitting) return;
    open = false;
    resetForm();
    onClose?.();
  }

  function resetForm() {
    manufacturerId = '';
    productCode = '';
    description = '';
    trackType = 'STRAIGHT';
    trackCode = 'CODE_83';
    withRoadbed = false;
    length = '';
    radius = '';
    error = null;
  }

  async function handleSubmit(e: Event) {
    e.preventDefault();

    if (!manufacturerId) {
      error = m.track_product_validation_manufacturer();
      return;
    }
    if (!productCode.trim()) {
      error = m.track_product_validation_code();
      return;
    }
    if (!description.trim()) {
      error = m.track_product_validation_name();
      return;
    }

    try {
      submitting = true;
      error = null;

      const productId = await service.createProduct({
        lang: localeState.activeLocale,
        manufacturerId: manufacturerId as ManufacturerId,
        productCode: productCode.trim(),
        description: description.trim(),
        details: null,
        trackType,
        trackCode,
        withRoadbed,
        length: length ? { Millimeters: length } : null,
        radius: radius ? { Millimeters: radius } : null
      });

      resetForm();
      onProductCreated?.(productId);
    } catch (err) {
      console.error('Failed to create product:', err);
      error = err instanceof Error ? err.message : m.track_product_toast_error();
    } finally {
      submitting = false;
    }
  }

  $effect(() => {
    if (open) {
      if (manufacturers.length > 0 && !manufacturerId) {
        manufacturerId = manufacturers[0].id;
      }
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
    <form onsubmit={handleSubmit} class="space-y-8 overflow-y-auto p-4 md:p-8">
      <ProductFormFields
        bind:manufacturerId
        bind:productCode
        bind:description
        bind:trackType
        bind:trackCode
        bind:withRoadbed
        bind:length
        bind:radius
        {submitting}
        {error}
        {manufacturers}
      />
      <ProductActionFooter onCancel={handleClose} onSubmit={handleSubmit} {submitting} />
    </form>
  </Dialog.Content>
</Dialog.Root>
