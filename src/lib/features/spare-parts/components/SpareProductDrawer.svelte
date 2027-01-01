<script lang="ts">
  import { manufacturerOptions } from '#lib/utils/favourite-options.ts';
  import { untrack } from 'svelte';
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
  import { sparePartsErrorMessage, sparePartTypeOptions } from '../utils/spare-parts';
  import { SpareProductEditor } from './SparePartsFormStates.svelte';

  interface Props {
    open?: boolean;
    /** The product to edit; a new one is created when missing */
    product?: SpareProductView | null;
    onSaved: (id: string) => void;
  }

  let { open = $bindable(false), product = null, onSaved }: Props = $props();

  const formId = $props.id();
  const editor = new SpareProductEditor();
  const validators = zod(spareProductSchema());

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  const error = $derived(editor.hasFailed ? m.scenery_error_load_form() : saveError);
  let formElement = $state<HTMLFormElement>();

  const { form, errors, tainted, isTainted, reset, validateForm } = superForm(
    defaults(spareProductForm(null), validators),
    { id: formId, SPA: true, dataType: 'json', validators }
  );

  $effect.pre(() => {
    if (!open) return;
    saveError = null;
    reset({ data: spareProductForm(product) });
  });

  $effect(() => {
    // What the load changes must not start it again
    if (open) untrack(() => void editor.load());
  });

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
      // A disabled field can't take the focus
      isSaving = false;
      void focusFirstError(formElement);
      return;
    }
    const args = toSpareProductArgs(data);
    if (!args) return;
    const result = await editor.save(product?.id ?? null, args);
    if (!result.ok) {
      saveError =
        result.error.kind === 'conflict'
          ? m.spare_parts_error_duplicate_name()
          : sparePartsErrorMessage(result.error, m.scenery_error_save_product());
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

  {#if editor.isLoading}
    <PurchaseLoadingState />
  {:else if !editor.hasFailed}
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
      <div class="grid gap-4 sm:grid-cols-2">
        <FormSelect
          id="spare-product-manufacturer"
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
          id="spare-product-code"
          label={m.scenery_product_code()}
          bind:value={$form.productCode}
          error={$errors.productCode?.[0]}
          disabled={isSaving}
        />
      </div>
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
      disabled={editor.isLoading || editor.hasFailed}
    />
  {/snippet}
</DrawerShell>
