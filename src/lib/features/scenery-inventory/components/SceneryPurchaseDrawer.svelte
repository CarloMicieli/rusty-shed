<script lang="ts">
  import { purchaseErrorMessage } from '#lib/services/purchase-errors.ts';
  import { preferredCurrency } from '#lib/utils/preferred-currency.ts';
  import { getLocalTimeZone, today } from '@internationalized/date';
  import Pencil from '@lucide/svelte/icons/pencil';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { SceneryPurchaseView } from '#lib/bindings.ts';
  import { Button, DatePickerInput } from '#lib/components/index.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormCurrency,
    FormPrice,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { PurchaseLoadingState } from '#lib/features/accessories/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { sceneryPurchaseSchema } from '#lib/schemas/scenery-forms.ts';
  import type { SceneryPurchaseForm } from '#lib/schemas/scenery-forms.ts';
  import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
  import { localeState } from '#lib/stores/locale.svelte.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getSceneryInventoryContext } from '../services/SceneryInventoryService.svelte';
  import { sceneryTitle } from '../utils/scenery-items';
  import SceneryProductDrawer from './SceneryProductDrawer.svelte';

  interface Props {
    open?: boolean;
    inventoryId: string;
    /** The purchase to edit; a new one is added when missing */
    purchase?: SceneryPurchaseView | null;
    /** The product already chosen for a new purchase */
    productId?: string;
    onSaved: () => void;
    /** A product was created or changed, whether or not the purchase is saved */
    onProductSaved: () => void;
  }

  interface Option {
    value: string;
    label: string;
  }

  let {
    open = $bindable(false),
    inventoryId,
    purchase = null,
    productId = '',
    onSaved,
    onProductSaved
  }: Props = $props();

  const formId = $props.id();
  const service = getSceneryInventoryContext();
  const validators = zod(sceneryPurchaseSchema());

  let products = $state.raw<Option[]>([]);
  let sellers = $state.raw<Option[]>([]);
  let isLoading = $state(false);
  let loadFailed = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();
  let productOpen = $state(false);
  let editedProductId = $state<string | null>(null);

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(initialValues(), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  const total = $derived(($form.price ?? 0) * ($form.quantity ?? 0));

  /** When editing, the price is the total: it is what gets stored */
  function initialValues(): SceneryPurchaseForm {
    return {
      sceneryId: purchase?.product.id ?? productId,
      quantity: purchase?.quantity ?? 1,
      price: purchase?.price.amount ?? null,
      currency: purchase?.price.currency ?? preferredCurrency(),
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

  async function loadProducts() {
    const views = await service.fetchProducts(localeState.activeLocale);
    products = views.map((product) => ({
      value: product.id,
      label: `${sceneryTitle(product)} · ${product.manufacturerName} ${product.productCode}`
    }));
  }

  async function load() {
    isLoading = true;
    loadFailed = false;
    try {
      const [all] = await Promise.all([service.fetchSellers(), loadProducts()]);
      sellers = all.map(({ id: value, name: label }) => ({ value, label }));
    } catch (err) {
      console.error('[Scenery] Failed to load the purchase form:', err);
      loadFailed = true;
      error = m.scenery_error_load_form();
    } finally {
      isLoading = false;
    }
  }

  function openProduct(id: string | null) {
    editedProductId = id;
    productOpen = true;
  }

  async function handleProductSaved(id: string) {
    onProductSaved();
    try {
      await loadProducts();
      $form.sceneryId = id;
    } catch (err) {
      console.error('[Scenery] Failed to load the products:', err);
      error = m.scenery_error_load_form();
    }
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
      if (data.quantity === null || data.price === null) return;
      await service.savePurchase(purchase?.id ?? null, {
        inventoryId,
        sceneryId: data.sceneryId,
        quantity: data.quantity,
        price: {
          amount: purchase ? data.price : data.price * data.quantity,
          currency: data.currency
        },
        sellerId: data.sellerId || null,
        purchaseDate: data.purchaseDate
      });
      open = false;
      onSaved();
    } catch (err) {
      console.error('[Scenery] Failed to save the purchase:', err);
      error = purchaseErrorMessage(
        err,
        `${m.scenery_error_save_purchase()}: ${getErrorMessage(normalizeError(err))}`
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
  labelledby="scenery-purchase-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="scenery-purchase-title"
      title={purchase ? m.scenery_purchase_edit() : m.scenery_purchase_add()}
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
      <div>
        <FormSelect
          id="scenery-purchase-product"
          label={m.scenery_product()}
          options={products}
          bind:value={$form.sceneryId}
          placeholder={m.scenery_product_placeholder()}
          error={$errors.sceneryId?.[0]}
          disabled={isSaving}
          onQuickAdd={() => openProduct(null)}
          quickAddLabel={m.scenery_product_create()}
          isSearchable
          required
        />
        {#if $form.sceneryId}
          <Button
            type="button"
            variant="ghost"
            class="mt-1 h-11 px-2 text-muted-foreground md:h-9"
            disabled={isSaving}
            onclick={() => openProduct($form.sceneryId)}
          >
            <Pencil size={14} aria-hidden="true" />
            {m.scenery_product_edit()}
          </Button>
        {/if}
      </div>
      <div class="grid grid-cols-2 gap-4">
        <FormInput
          id="scenery-purchase-quantity"
          type="number"
          min="1"
          label={m.track_purchase_field_quantity()}
          bind:value={$form.quantity}
          error={$errors.quantity?.[0]}
          disabled={isSaving}
          required
        />
        <div>
          <FormPrice
            id="scenery-purchase-price"
            label={purchase
              ? m.track_purchase_field_total_price()
              : m.track_purchase_field_market_price()}
            bind:value={$form.price}
            symbol={regionalManager.getCurrencySymbol($form.currency)}
            placeholder={m.placeholder_amount()}
            error={$errors.price?.[0]}
            disabled={isSaving}
            required
          />
          {#if !purchase && ($form.quantity ?? 0) > 1 && $form.price}
            <p class="mt-1 text-xs text-muted-foreground">
              {m.track_purchase_total()}: {regionalManager.formatCurrencyWith(
                total,
                $form.currency
              )}
            </p>
          {/if}
        </div>
      </div>
      <FormCurrency
        id="scenery-purchase-currency"
        bind:value={$form.currency}
        disabled={isSaving}
      />
      <FormSelect
        id="scenery-purchase-seller"
        label={m.track_purchase_field_seller()}
        options={sellers}
        bind:value={$form.sellerId}
        emptyOption={{ value: '', label: m.track_purchase_field_no_seller() }}
        disabled={isSaving}
        isSearchable
      />
      <div class="space-y-1">
        <label
          for="scenery-purchase-date"
          class="text-[10px] font-bold text-muted-foreground uppercase"
        >
          {m.track_purchase_field_transaction_date()} *
        </label>
        <DatePickerInput
          id="scenery-purchase-date"
          bind:value={$form.purchaseDate}
          maxValue={today(getLocalTimeZone())}
          disabled={isSaving}
          aria-invalid={$errors.purchaseDate ? 'true' : undefined}
          aria-describedby={$errors.purchaseDate ? 'scenery-purchase-date-error' : undefined}
        />
        {#if $errors.purchaseDate}
          <p id="scenery-purchase-date-error" class="text-xs text-destructive">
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

<SceneryProductDrawer
  bind:open={productOpen}
  productId={editedProductId}
  onSaved={(id) => void handleProductSaved(id)}
/>
