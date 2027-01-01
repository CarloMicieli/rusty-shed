<script lang="ts">
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { untrack } from 'svelte';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { SparePurchaseView } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { PurchaseFields } from '#lib/features/accessories/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    isSparePartCount,
    sparePurchaseSchema,
    toSparePurchaseArgs
  } from '#lib/schemas/spare-parts-forms.ts';
  import type { SparePurchaseForm } from '#lib/schemas/spare-parts-forms.ts';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getSparePartsContext } from '../SparePartsState.svelte';
  import { spareProductTitle, sparePartsErrorMessage } from '../utils/spare-parts';
  import { SparePurchaseOptions } from './SparePartsFormStates.svelte';
  import SpareProductDrawer from './SpareProductDrawer.svelte';

  interface Props {
    open?: boolean;
    /** The purchase to edit; a new one is added when missing */
    purchase?: SparePurchaseView | null;
    /** The product of the purchase, or the one already chosen for a new purchase */
    productId?: string;
    /** The purchase was saved, so what was spent has changed */
    onSaved: () => void;
  }

  let { open = $bindable(false), purchase = null, productId = '', onSaved }: Props = $props();

  const formId = $props.id();
  const spareParts = getSparePartsContext();
  const options = new SparePurchaseOptions();
  const validators = zod(sparePurchaseSchema());

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  let productOpen = $state(false);

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(initialValues(), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  /** A past purchase keeps the package size it was made with */
  const packageSize = $derived(
    purchase?.packageSize ??
      options.products.find((product) => product.id === $form.spareProductId)?.packageSize
  );
  const summary = $derived(
    packageSize && isSparePartCount($form.quantity) && $form.unitPrice
      ? m.spare_parts_purchase_summary({
          total: regionalManager.formatCurrencyWith(
            $form.unitPrice * $form.quantity,
            $form.currency
          ),
          pieces: packageSize * $form.quantity
        })
      : null
  );

  function initialValues(): SparePurchaseForm {
    return {
      spareProductId: productId,
      quantity: purchase?.quantity ?? 1,
      unitPrice: purchase?.unitPrice.amount ?? null,
      currency: purchase?.unitPrice.currency ?? preferredCurrency(),
      sellerId: purchase?.sellerId ?? '',
      purchaseDate: purchase?.purchaseDate ?? today(getLocalTimeZone()).toString()
    };
  }

  $effect.pre(() => {
    if (!open) return;
    saveError = null;
    reset({ data: initialValues() });
  });

  $effect(() => {
    // What the load changes must not start it again
    if (open) untrack(() => void options.load());
  });

  async function handleProductSaved(id: string) {
    // Whether or not the purchase is saved, the page shows the new product
    void spareParts.load();
    const result = await options.reloadProducts();
    if (result.ok) {
      $form.spareProductId = id;
    } else {
      saveError = m.scenery_error_load_form();
    }
  }

  async function handleSubmit() {
    if (isSaving || options.isLoading || options.hasFailed) return;
    isSaving = true;
    saveError = null;
    await save();
    isSaving = false;
  }

  async function save() {
    const { valid, data } = await validateForm({ update: true });
    if (!valid) return;
    const args = toSparePurchaseArgs(data);
    if (!args) return;
    const result = await spareParts.savePurchase(data.spareProductId, purchase?.id ?? null, args);
    if (result.ok) {
      open = false;
      onSaved();
      return;
    }
    // A missing exchange rate can be worked around, and its message tells how
    saveError =
      result.error.kind === 'exchange_rate'
        ? getErrorMessage(result.error)
        : sparePartsErrorMessage(result.error, m.scenery_error_save_purchase());
  }
</script>

<DrawerShell
  {open}
  onClose={() => !isSaving && (open = false)}
  size="md"
  hasChanges={isTainted($tainted)}
  labelledby="spare-purchase-title"
  error={saveError}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="spare-purchase-title"
      title={purchase ? m.spare_parts_purchase_edit() : m.spare_parts_purchase_add()}
      icon={ShoppingCart}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  <DrawerForm
    class="space-y-5"
    onSubmit={handleSubmit}
    isLoading={options.isLoading}
    hasFailed={options.hasFailed}
    onRetry={() => void options.load()}
  >
    <!-- A purchase cannot move to another product, as its pieces may be in use -->
    <PurchaseFields
      id="spare-purchase"
      products={options.products.map((product) => ({
        value: product.id,
        label: spareProductTitle(product)
      }))}
      sellers={options.sellers}
      bind:productId={$form.spareProductId}
      bind:quantity={$form.quantity}
      bind:unitPrice={$form.unitPrice}
      bind:currency={$form.currency}
      bind:sellerId={$form.sellerId}
      bind:purchaseDate={$form.purchaseDate}
      onAddProduct={purchase ? undefined : () => (productOpen = true)}
      addProductLabel={m.scenery_product_create()}
      quantityLabel={m.spare_parts_packages()}
      priceLabel={m.spare_parts_package_price()}
      {summary}
      errors={{
        productId: $errors.spareProductId?.[0],
        quantity: $errors.quantity?.[0],
        unitPrice: $errors.unitPrice?.[0],
        purchaseDate: $errors.purchaseDate?.[0]
      }}
      disabled={isSaving}
    />
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={purchase ? m.common_save() : m.track_purchase_submit()}
      onCancel={requestClose}
      submitting={isSaving}
      disabled={options.isLoading || options.hasFailed}
    />
  {/snippet}
</DrawerShell>

<SpareProductDrawer bind:open={productOpen} onSaved={(id) => void handleProductSaved(id)} />
