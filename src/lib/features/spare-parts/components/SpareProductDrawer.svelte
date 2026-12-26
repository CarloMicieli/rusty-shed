<script lang="ts">
  import Bolt from '@lucide/svelte/icons/bolt';
  import { defaults, superForm } from 'sveltekit-superforms';
  import { zod4 as zod } from 'sveltekit-superforms/adapters';
  import type { SpareProductView } from '#lib/bindings.ts';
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
    spareProductForm,
    spareProductSchema,
    toSpareProductArgs
  } from '#lib/schemas/spare-parts-forms.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { getSparePartsContext } from '../services/SparePartsService.svelte';
  import { isConflict } from '#lib/shared/services/index.ts';
  import { sparePartsErrorMessage, sparePartTypeOptions } from '../utils/spare-parts';

  interface Props {
    open?: boolean;
    /** The product to edit; a new one is created when missing */
    product?: SpareProductView | null;
    onSaved: (id: string) => void;
  }

  let { open = $bindable(false), product = null, onSaved }: Props = $props();

  const formId = $props.id();
  const service = getSparePartsContext();
  const validators = zod(spareProductSchema());

  let manufacturers = $state.raw<{ value: string; label: string }[]>([]);
  let isLoading = $state(false);
  let loadFailed = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(spareProductForm(null), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  $effect.pre(() => {
    if (!open) return;
    error = null;
    reset({ data: spareProductForm(product) });
  });

  $effect(() => {
    if (open) void load();
  });

  async function load() {
    isLoading = true;
    loadFailed = false;
    try {
      const all = await service.fetchManufacturers();
      manufacturers = all.map(({ id: value, name: label }) => ({ value, label }));
    } catch (err) {
      console.error('[SpareParts] Failed to load the product form:', err);
      loadFailed = true;
      error = m.scenery_error_load_form();
    } finally {
      isLoading = false;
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
      const args = toSpareProductArgs(data);
      if (!args) return;
      const id = await service.saveProduct(product?.id ?? null, args);
      open = false;
      onSaved(id);
    } catch (err) {
      console.error('[SpareParts] Failed to save the product:', err);
      error = isConflict(err)
        ? m.spare_parts_error_duplicate_name()
        : sparePartsErrorMessage(err, m.scenery_error_save_product());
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
  labelledby="spare-product-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="spare-product-title"
      title={product ? m.scenery_product_edit() : m.scenery_product_create()}
      icon={Bolt}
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
      <FormInput
        id="spare-product-name"
        label={m.spare_parts_name()}
        bind:value={$form.name}
        error={$errors.name?.[0]}
        disabled={isSaving}
        required
      />
      <FormSelect
        id="spare-product-manufacturer"
        label={m.scenery_manufacturer()}
        options={manufacturers}
        bind:value={$form.manufacturerId}
        placeholder={m.wishlist_modal_manufacturer_placeholder()}
        error={$errors.manufacturerId?.[0]}
        disabled={isSaving}
        isSearchable
        required
      />
      <div class="grid gap-4 sm:grid-cols-2">
        <FormSelect
          id="spare-product-type"
          label={m.spare_parts_type()}
          options={sparePartTypeOptions()}
          bind:value={$form.partType}
          error={$errors.partType?.[0]}
          disabled={isSaving}
          required
        />
        <div>
          <FormInput
            id="spare-product-package-size"
            type="number"
            min="1"
            label={m.spare_parts_package_size()}
            bind:value={$form.packageSize}
            error={$errors.packageSize?.[0]}
            aria-describedby={product ? 'spare-product-package-size-hint' : undefined}
            disabled={isSaving}
            required
          />
          {#if product && !$errors.packageSize}
            <p id="spare-product-package-size-hint" class="mt-1 text-xs text-muted-foreground">
              {m.spare_parts_package_size_hint()}
            </p>
          {/if}
        </div>
      </div>
      <div class="space-y-1">
        <label
          for="spare-product-description"
          class="text-[10px] font-bold text-muted-foreground uppercase"
        >
          {m.spare_parts_description()}
        </label>
        <textarea
          id="spare-product-description"
          class="flex min-h-20 w-full rounded-md border border-border bg-card px-3 py-2 text-sm text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50 aria-invalid:border-destructive"
          bind:value={$form.description}
          disabled={isSaving}
          aria-invalid={$errors.description ? 'true' : undefined}
          aria-describedby={$errors.description ? 'spare-product-description-error' : undefined}
        ></textarea>
        {#if $errors.description}
          <p id="spare-product-description-error" class="text-xs text-destructive">
            {$errors.description[0]}
          </p>
        {/if}
      </div>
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
