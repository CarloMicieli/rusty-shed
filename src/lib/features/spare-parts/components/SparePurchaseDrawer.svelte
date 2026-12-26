<script lang="ts">
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { purchaseErrorMessage } from '#lib/services/purchase-errors.ts';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type {
    Manufacturer,
    Seller,
    SellerView,
    SpareProductView,
    SparePurchaseView
  } from '#lib/bindings.ts';
  import { DatePickerInput } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormCurrency,
    FormPrice,
    FormSelect,
    QuickAddShell
  } from '#lib/components/drawer/index.ts';
  import { PurchaseLoadingState } from '#lib/features/accessories/index.ts';
  import QuickAddEntityForm from '#lib/features/quick-add/QuickAddEntityForm.svelte';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    isSparePartCount,
    sparePurchaseSchema,
    toSparePurchaseArgs
  } from '#lib/schemas/spare-parts-forms.ts';
  import type { SparePurchaseForm } from '#lib/schemas/spare-parts-forms.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getSparePartsContext } from '../services/SparePartsService.svelte';
  import { spareProductTitle, sparePartsErrorMessage } from '../utils/spare-parts';
  import SpareProductDrawer from './SpareProductDrawer.svelte';

  interface Props {
    open?: boolean;
    /** The purchase to edit; a new one is added when missing */
    purchase?: SparePurchaseView | null;
    /** The product of the purchase, or the one already chosen for a new purchase */
    productId?: string;
    onSaved: () => void;
    /** A product was created, whether or not the purchase is saved */
    onProductSaved: () => void;
  }

  let {
    open = $bindable(false),
    purchase = null,
    productId = '',
    onSaved,
    onProductSaved
  }: Props = $props();

  const formId = $props.id();
  const service = getSparePartsContext();
  const validators = zod(sparePurchaseSchema());

  let products = $state.raw<SpareProductView[]>([]);
  let sellers = $state.raw<Pick<SellerView, 'id' | 'name'>[]>([]);
  let isLoading = $state(false);
  let loadFailed = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();
  let productOpen = $state(false);
  let sellerOpen = $state(false);
  let sellerDirty = $state(false);

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(initialValues(), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  /** A past purchase keeps the package size it was made with */
  const packageSize = $derived(
    purchase?.packageSize ??
      products.find((product) => product.id === $form.spareProductId)?.packageSize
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
    error = null;
    reset({ data: initialValues() });
  });

  $effect(() => {
    if (open) void load();
  });

  async function load() {
    isLoading = true;
    loadFailed = false;
    try {
      [sellers, products] = await Promise.all([service.fetchSellers(), service.fetchProducts()]);
    } catch (err) {
      console.error('[SpareParts] Failed to load the purchase form:', err);
      loadFailed = true;
      error = m.scenery_error_load_form();
    } finally {
      isLoading = false;
    }
  }

  async function handleProductSaved(id: string) {
    onProductSaved();
    try {
      products = await service.fetchProducts();
      $form.spareProductId = id;
    } catch (err) {
      console.error('[SpareParts] Failed to load the products:', err);
      error = m.scenery_error_load_form();
    }
  }

  function closeSeller() {
    if (sellerDirty && !window.confirm(m.quick_add_dirty_discard_confirm())) return;
    sellerOpen = false;
    sellerDirty = false;
  }

  function handleSellerSaved({ id, name }: Manufacturer | Seller) {
    sellers = [...sellers, { id, name }];
    $form.sellerId = id;
    sellerOpen = false;
    sellerDirty = false;
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving || isLoading || loadFailed) return;
    isSaving = true;
    error = null;
    try {
      const { valid, data } = await validateForm({ update: true });
      if (!valid) {
        void focusFirstError(formElement);
        return;
      }
      const args = toSparePurchaseArgs(data);
      if (!args) return;
      await service.savePurchase(data.spareProductId, purchase?.id ?? null, args);
      open = false;
      onSaved();
    } catch (err) {
      console.error('[SpareParts] Failed to save the purchase:', err);
      error = purchaseErrorMessage(
        err,
        sparePartsErrorMessage(err, m.scenery_error_save_purchase())
      );
    } finally {
      isSaving = false;
    }
  }
</script>

<DrawerShell
  {open}
  onClose={() => !isSaving && (open = false)}
  size="xl"
  hasChanges={isTainted($tainted)}
  labelledby="spare-purchase-title"
  {error}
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

  {#if isLoading}
    <PurchaseLoadingState />
  {:else if !loadFailed}
    <form bind:this={formElement} class="space-y-5" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <!-- A purchase cannot move to another product, as its pieces may be in use -->
      <FormSelect
        id="spare-purchase-product"
        label={m.scenery_product()}
        options={products.map((product) => ({
          value: product.id,
          label: spareProductTitle(product)
        }))}
        bind:value={$form.spareProductId}
        placeholder={m.scenery_product_placeholder()}
        error={$errors.spareProductId?.[0]}
        disabled={isSaving || purchase !== null}
        onQuickAdd={purchase ? undefined : () => (productOpen = true)}
        quickAddLabel={m.scenery_product_create()}
        isSearchable
        required
      />
      <div>
        <div class="grid grid-cols-2 gap-4">
          <FormInput
            id="spare-purchase-quantity"
            type="number"
            min="1"
            label={m.spare_parts_packages()}
            bind:value={$form.quantity}
            error={$errors.quantity?.[0]}
            disabled={isSaving}
            required
          />
          <FormPrice
            id="spare-purchase-price"
            label={m.spare_parts_package_price()}
            bind:value={$form.unitPrice}
            symbol={regionalManager.getCurrencySymbol($form.currency)}
            placeholder={m.placeholder_amount()}
            error={$errors.unitPrice?.[0]}
            disabled={isSaving}
            required
          />
        </div>
        <!-- Always takes its space: it appears when the price loses the focus, and would otherwise
             move the field being clicked -->
        <p class="mt-2 min-h-5 text-sm text-muted-foreground tabular-nums" aria-live="polite">
          {summary}
        </p>
      </div>
      <FormCurrency id="spare-purchase-currency" bind:value={$form.currency} disabled={isSaving} />
      <FormSelect
        id="spare-purchase-seller"
        label={m.track_purchase_field_seller()}
        options={sellers.map(({ id: value, name: label }) => ({ value, label }))}
        bind:value={$form.sellerId}
        placeholder={m.spare_parts_seller_placeholder()}
        error={$errors.sellerId?.[0]}
        disabled={isSaving}
        onQuickAdd={() => (sellerOpen = true)}
        quickAddLabel={m.quick_add_drawer_title_seller()}
        isSearchable
        required
      />
      <div class="space-y-1">
        <label
          for="spare-purchase-date"
          class="text-[10px] font-bold text-muted-foreground uppercase"
        >
          {m.track_purchase_field_transaction_date()} *
        </label>
        <DatePickerInput
          id="spare-purchase-date"
          bind:value={$form.purchaseDate}
          maxValue={today(getLocalTimeZone())}
          disabled={isSaving}
          aria-invalid={$errors.purchaseDate ? 'true' : undefined}
          aria-describedby={$errors.purchaseDate ? 'spare-purchase-date-error' : undefined}
        />
        {#if $errors.purchaseDate}
          <p id="spare-purchase-date-error" class="text-xs text-destructive">
            {$errors.purchaseDate[0]}
          </p>
        {/if}
      </div>
    </form>
  {/if}

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={purchase ? m.common_save() : m.track_purchase_submit()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSaving}
      disabled={isLoading || loadFailed}
    />
  {/snippet}
</DrawerShell>

<SpareProductDrawer bind:open={productOpen} onSaved={(id) => void handleProductSaved(id)} />

<QuickAddShell open={sellerOpen} title={m.quick_add_drawer_title_seller()} onDismiss={closeSeller}>
  {#if sellerOpen}
    <QuickAddEntityForm
      target="seller"
      existingNames={sellers.map(({ name }) => name)}
      onSuccess={handleSellerSaved}
      onCancel={closeSeller}
      onDirtyChange={(dirty) => (sellerDirty = dirty)}
    />
  {/if}

  {#snippet footer()}
    <div class="text-xs text-muted-foreground">{m.quick_add_footer_hint()}</div>
  {/snippet}
</QuickAddShell>
