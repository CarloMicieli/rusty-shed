<script lang="ts">
  import { manufacturerOptions } from '#lib/utils/favourite-options.ts';
  import { untrack } from 'svelte';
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
  import { getErrorMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { sceneryCategoryOptions } from '../utils/scenery-categories';
  import { sceneryScaleOptions } from '../utils/scenery-items';
  import ProductTextFields from './ProductTextFields.svelte';
  import { SceneryProductEditor } from './SceneryFormStates.svelte';

  interface Props {
    open?: boolean;
    /** The product to edit; a new one is created when missing */
    productId?: string | null;
    onSaved: (id: string) => void;
  }

  let { open = $bindable(false), productId = null, onSaved }: Props = $props();

  const formId = $props.id();
  const editor = new SceneryProductEditor();
  const validators = zod(sceneryProductSchema(localeState.activeLocale));

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  const error = $derived(editor.hasFailed ? m.scenery_error_load_form() : saveError);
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
    if (!open) return;
    const id = productId;
    untrack(() => {
      const { favouriteScale } = settingsState.settings;
      saveError = null;
      language = localeState.activeLocale;
      void editor.load(id, (product) =>
        reset({ data: sceneryProductForm(product, favouriteScale) })
      );
    });
  });

  function errorMessage(failure: NormalizedError): string {
    if (failure.kind === 'conflict') return m.scenery_error_duplicate_code();
    return `${m.scenery_error_save_product()}: ${getErrorMessage(failure)}`;
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving || editor.isLoading || editor.hasFailed) return;
    isSaving = true;
    saveError = null;
    await save();
    isSaving = false;
  }

  async function save() {
    const { valid, data } = await validateForm({ update: true });
    if (!valid) {
      // Texts in the other languages are out of sight
      const failing = SCENERY_LANGUAGES.filter((lang) => textErrors[lang]);
      if (failing.length > 0 && !failing.includes(language)) language = failing[0];
      // A disabled field can't take the focus
      isSaving = false;
      void focusFirstError(formElement);
      return;
    }
    const result = await editor.save(productId, toSceneryProductArgs(data));
    if (!result.ok) {
      saveError = errorMessage(result.error);
      return;
    }
    open = false;
    onSaved(result.data);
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

  {#if editor.isLoading}
    <PurchaseLoadingState />
  {:else if !editor.hasFailed}
    <form bind:this={formElement} class="space-y-6" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <div class="grid gap-4 sm:grid-cols-2">
        <FormSelect
          id="scenery-manufacturer"
          label={m.scenery_manufacturer()}
          options={manufacturerOptions(editor.manufacturers)}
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
          id="scenery-category"
          label={m.scenery_category()}
          options={sceneryCategoryOptions()}
          emptyOption={{ value: '', label: m.scenery_category_none() }}
          bind:value={$form.category}
          disabled={isSaving}
          isSearchable
        />
        <FormSelect
          id="scenery-scale"
          label={m.scenery_scale()}
          options={sceneryScaleOptions()}
          bind:value={$form.scale}
          placeholder={m.scenery_scale_placeholder()}
          hint={m.scenery_scale_hint()}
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
      disabled={editor.isLoading || editor.hasFailed}
    />
  {/snippet}
</DrawerShell>
