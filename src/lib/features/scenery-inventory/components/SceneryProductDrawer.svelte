<script lang="ts">
  import Package from '@lucide/svelte/icons/package';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { Language } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { PurchaseLoadingState } from '#lib/features/accessories/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    SCENERY_LANGUAGES,
    sceneryProductForm,
    sceneryProductSchema,
    toSceneryProductArgs
  } from '#lib/schemas/scenery-forms.ts';
  import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
  import { isConflict } from '#lib/shared/services/index.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getSceneryInventoryContext } from '../services/SceneryInventoryService.svelte';
  import { sceneryScaleOptions } from '../utils/scenery-items';
  import ProductTextFields from './ProductTextFields.svelte';

  interface Props {
    open?: boolean;
    /** The product to edit; a new one is created when missing */
    productId?: string | null;
    onSaved: (id: string) => void;
  }

  let { open = $bindable(false), productId = null, onSaved }: Props = $props();

  const formId = $props.id();
  const service = getSceneryInventoryContext();
  const validators = zod(sceneryProductSchema(localeState.activeLocale));

  let manufacturers = $state.raw<{ value: string; label: string }[]>([]);
  let isLoading = $state(false);
  let loadFailed = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();
  let language = $state<Language>(localeState.activeLocale);

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(sceneryProductForm(null), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  const textErrors = $derived<Partial<Record<Language, string>>>(
    Object.fromEntries(
      SCENERY_LANGUAGES.flatMap((lang) => {
        const message = $errors.translations?.[lang]?.description?.[0];
        return message ? [[lang, message]] : [];
      })
    )
  );

  $effect(() => {
    if (open) void load(productId);
  });

  async function load(id: string | null) {
    isLoading = true;
    loadFailed = false;
    error = null;
    language = localeState.activeLocale;
    try {
      const [all, product] = await Promise.all([
        service.fetchManufacturers(),
        id === null ? null : service.fetchProduct(id)
      ]);
      // It may have been closed or opened on another product in the meantime
      if (!open || id !== productId) return;
      manufacturers = all.map(({ id: value, name: label }) => ({ value, label }));
      reset({ data: sceneryProductForm(product) });
    } catch (err) {
      console.error('[Scenery] Failed to load the product:', err);
      loadFailed = true;
      error = m.scenery_error_load_form();
    }
    isLoading = false;
  }

  function errorMessage(err: unknown): string {
    if (isConflict(err)) {
      return m.scenery_error_duplicate_code();
    }
    return `${m.scenery_error_save_product()}: ${getErrorMessage(normalizeError(err))}`;
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving || isLoading || loadFailed) return;
    isSaving = true;
    error = null;
    try {
      const result = await validateForm({ update: true });
      if (!result.valid) {
        // Texts in the other languages are out of sight
        const failing = SCENERY_LANGUAGES.filter((lang) => textErrors[lang]);
        if (failing.length > 0 && !failing.includes(language)) language = failing[0];
        void focusFirstError(formElement);
        return;
      }
      const id = await service.saveProduct(productId, toSceneryProductArgs(result.data));
      open = false;
      onSaved(id);
    } catch (err) {
      console.error('[Scenery] Failed to save the product:', err);
      error = errorMessage(err);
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
  labelledby="scenery-product-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="scenery-product-title"
      title={productId ? m.scenery_product_edit() : m.scenery_product_create()}
      icon={Package}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  {#if isLoading}
    <PurchaseLoadingState />
  {:else if !loadFailed}
    <form bind:this={formElement} class="space-y-6" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <div class="grid gap-4 sm:grid-cols-2">
        <FormSelect
          id="scenery-manufacturer"
          label={m.scenery_manufacturer()}
          options={manufacturers}
          bind:value={$form.manufacturerId}
          placeholder={m.wishlist_modal_manufacturer_placeholder()}
          error={$errors.manufacturerId?.[0]}
          disabled={isSaving}
          isSearchable
          required
        />
        <FormInput
          id="scenery-product-code"
          label={m.scenery_product_code()}
          bind:value={$form.productCode}
          error={$errors.productCode?.[0]}
          disabled={isSaving}
          required
        />
        <FormSelect
          id="scenery-scale"
          label={m.scenery_scale()}
          options={sceneryScaleOptions()}
          bind:value={$form.scale}
          placeholder={m.scenery_scale_placeholder()}
          error={$errors.scale?.[0]}
          disabled={isSaving}
          required
        />
        <div>
          <FormInput
            id="scenery-delivery-date"
            label={m.scenery_delivery_date()}
            bind:value={$form.deliveryDate}
            error={$errors.deliveryDate?.[0]}
            aria-describedby="scenery-delivery-date-hint"
            disabled={isSaving}
          />
          {#if !$errors.deliveryDate}
            <p id="scenery-delivery-date-hint" class="mt-1 text-xs text-muted-foreground">
              {m.scenery_delivery_date_hint()}
            </p>
          {/if}
        </div>
      </div>
      <div class="grid grid-cols-3 gap-4">
        <FormInput
          id="scenery-length"
          type="number"
          min="1"
          label={m.scenery_length()}
          bind:value={$form.lengthMm}
          error={$errors.lengthMm?.[0]}
          disabled={isSaving}
        />
        <FormInput
          id="scenery-width"
          type="number"
          min="1"
          label={m.scenery_width()}
          bind:value={$form.widthMm}
          error={$errors.widthMm?.[0]}
          disabled={isSaving}
        />
        <FormInput
          id="scenery-height"
          type="number"
          min="1"
          label={m.scenery_height()}
          bind:value={$form.heightMm}
          error={$errors.heightMm?.[0]}
          disabled={isSaving}
        />
      </div>
      <ProductTextFields
        bind:texts={$form.translations}
        bind:language
        errors={textErrors}
        disabled={isSaving}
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
      disabled={isLoading || loadFailed}
    />
  {/snippet}
</DrawerShell>
