<script lang="ts">
  /** Adds what the user already has to the stock: a product and how many, without a purchase. */
  import PackagePlus from '@lucide/svelte/icons/package-plus';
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
  import { MAX_COUNT } from '#lib/schemas/common.ts';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import type { SelectOption } from '#lib/types/select-option.ts';

  interface Props {
    products: SelectOption[];
    isLoading: boolean;
    hasFailed: boolean;
    onRetry: () => void;
    onClose: () => void;
    /** Opens the form of a new product, which is then given to `choose` */
    onCreateProduct: () => void;
    onSave: (productId: string, quantity: number) => Promise<SafeResult<unknown>>;
  }

  const { products, isLoading, hasFailed, onRetry, onClose, onCreateProduct, onSave }: Props =
    $props();

  interface StockForm {
    productId: string;
    quantity: number | null;
  }

  const form = createDrawerForm<StockForm, Partial<Record<keyof StockForm, string>>>({
    initial: () => ({ productId: '', quantity: 1 }),
    validate: ({ productId, quantity }) => ({
      productId: productId ? undefined : m.track_purchase_validation_product(),
      quantity:
        quantity !== null && Number.isInteger(quantity) && quantity >= 1 && quantity <= MAX_COUNT
          ? undefined
          : m.spare_parts_validation_count()
    })
  });

  let isSaving = $state(false);
  let error = $state<string | null>(null);

  /** Chooses a product, such as one that was just created */
  export function choose(productId: string) {
    error = null;
    form.values.productId = productId;
  }

  /** Tells what went wrong outside of the drawer */
  export function fail(message: string) {
    error = message;
  }

  async function handleSubmit() {
    if (isSaving || isLoading || hasFailed) return;
    form.touch();
    error = null;
    const { productId, quantity } = form.values;
    if (!form.isValid || quantity === null) return;
    isSaving = true;
    const result = await onSave(productId, quantity);
    isSaving = false;
    if (result.ok) onClose();
    else error = m.accessories_add_product_failed({ reason: getErrorMessage(result.error) });
  }
</script>

<DrawerShell
  open
  onClose={() => !isSaving && onClose()}
  size="xl"
  hasChanges={form.isDirty}
  labelledby="add-product-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="add-product-title"
      title={m.accessories_add_product()}
      icon={PackagePlus}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  <DrawerForm class="space-y-5" onSubmit={handleSubmit} {isLoading} {hasFailed} {onRetry}>
    <p class="max-w-prose text-sm text-muted-foreground">{m.accessories_add_product_hint()}</p>
    <FormSelect
      id="add-product-product"
      label={m.scenery_product()}
      options={products}
      bind:value={form.values.productId}
      placeholder={m.scenery_product_placeholder()}
      error={form.errors.productId}
      disabled={isSaving}
      onQuickAdd={onCreateProduct}
      quickAddLabel={m.scenery_product_create()}
      isSearchable
      required
    />
    <FormInput
      id="add-product-quantity"
      type="number"
      min="1"
      label={m.track_purchase_field_quantity()}
      bind:value={form.values.quantity}
      error={form.errors.quantity}
      disabled={isSaving}
      required
    />
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.accessories_add_product()}
      onCancel={requestClose}
      submitting={isSaving}
      disabled={isLoading || hasFailed}
    />
  {/snippet}
</DrawerShell>
