<script lang="ts">
  import { untrack } from 'svelte';
  import Plus from '@lucide/svelte/icons/plus';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput,
    FormSelect
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { quickAddFormSchema } from '#lib/schemas/quick-add-form.ts';
  import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
  import { countryOptions, isCountryCode } from '#lib/utils/countries.ts';
  import { focusFirstError } from '#lib/utils/first-error.ts';
  import { isNameRefused, quickAddFailureMessage } from './failure-message';
  import { QuickAddState } from './QuickAddState.svelte';
  import type { QuickAddEntity, QuickAddTarget, QuickAddValues } from './types';

  /** Open for as long as it is mounted */
  interface Props {
    target: QuickAddTarget;
    title?: string;
    existingNames: string[];
    initialValues?: Partial<QuickAddValues>;
    submitLabel?: string;
    /** Saves the values, instead of creating what they describe */
    onSubmit?: (values: QuickAddValues) => Promise<SafeResult<QuickAddEntity>>;
    onSuccess: (entity: QuickAddEntity) => void;
    onClose: () => void;
  }

  let {
    target,
    title,
    existingNames,
    initialValues = {},
    submitLabel,
    onSubmit,
    onSuccess,
    onClose
  }: Props = $props();

  type FieldErrors = Partial<Record<keyof QuickAddValues, string>>;

  const quickAdd = new QuickAddState();
  const storedCountry = untrack(() => (initialValues.countryCode ?? '').trim().toUpperCase());
  const form = createDrawerForm<QuickAddValues, FieldErrors>({
    initial: () => ({
      name: initialValues.name ?? '',
      websiteUrl: initialValues.websiteUrl ?? '',
      countryCode: storedCountry
    }),
    validate
  });

  /** What the backend refused, until the next attempt */
  let refused = $state.raw<FieldErrors>({});
  let saveError = $state<string | null>(null);
  let formElement = $state<HTMLFormElement>();

  const entityLabel = $derived.by(() => {
    switch (target) {
      case 'manufacturer':
        return m.quick_add_entity_manufacturer();
      case 'railwayCompany':
        return m.quick_add_entity_railway_company();
      case 'buyer':
        return m.quick_add_entity_buyer();
      default:
        return m.quick_add_entity_seller();
    }
  });
  const heading = $derived(
    title ??
      (target === 'manufacturer'
        ? m.quick_add_drawer_title_manufacturer()
        : m.quick_add_drawer_title_seller())
  );

  const countries = $derived.by(() => {
    const known = countryOptions(getLocale());
    // Free text was accepted once: what is stored stays visible until a country replaces it
    return storedCountry === '' || isCountryCode(storedCountry)
      ? known
      : [{ value: storedCountry, label: storedCountry }, ...known];
  });

  const isDuplicate = $derived.by(() => {
    const name = form.values.name.trim().toLowerCase();
    return name !== '' && existingNames.some((entry) => entry.trim().toLowerCase() === name);
  });
  // Shown while it is typed, without waiting for Save
  const nameError = $derived(
    isDuplicate
      ? m.quick_add_duplicate_warning({ entity: entityLabel })
      : (form.errors.name ?? refused.name)
  );

  function validate(values: QuickAddValues): FieldErrors {
    const { error } = quickAddFormSchema.safeParse(values);
    const fields = error?.flatten().fieldErrors;
    return {
      name: fields?.name?.[0],
      websiteUrl: fields?.websiteUrl?.[0],
      countryCode: fields?.countryCode?.[0]
    };
  }

  /** Tells next to its field that a name or a country was refused, and otherwise below the form */
  function showFailure(error: NormalizedError) {
    if (isNameRefused(error)) {
      refused = { name: quickAddFailureMessage(error, entityLabel) };
    } else if (error.fields?.countryCode) {
      refused = { countryCode: m.quick_add_country_unknown() };
    } else {
      saveError = quickAddFailureMessage(error, entityLabel);
    }
    void focusFirstError(formElement);
  }

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (quickAdd.isSaving) return;
    refused = {};
    saveError = null;
    form.touch();
    if (!form.isValid || isDuplicate) {
      void focusFirstError(formElement);
      return;
    }
    const result = await quickAdd.save(target, $state.snapshot(form.values), onSubmit);
    if (result.ok) onSuccess(result.data);
    else showFailure(result.error);
  }
</script>

<DrawerShell
  open
  onClose={() => !quickAdd.isSaving && onClose()}
  size="md"
  hasChanges={form.isDirty}
  labelledby="quick-add-title"
  error={saveError}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="quick-add-title"
      title={heading}
      icon={Plus}
      onClose={requestClose}
      disabled={quickAdd.isSaving}
    />
  {/snippet}

  <form bind:this={formElement} class="space-y-5" novalidate onsubmit={handleSubmit}>
    <!-- Lets Enter submit the form, as the footer is outside of it -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
    <FormInput
      id="quick-add-name"
      label={m.quick_add_field_name()}
      placeholder={m.quick_add_name_placeholder()}
      bind:value={form.values.name}
      error={nameError}
      disabled={quickAdd.isSaving}
      required
    />
    {#if target !== 'railwayCompany'}
      <FormInput
        id="quick-add-website"
        label={m.quick_add_field_website()}
        placeholder={m.quick_add_website_placeholder()}
        bind:value={form.values.websiteUrl}
        error={form.errors.websiteUrl}
        disabled={quickAdd.isSaving}
      />
    {/if}
    <FormSelect
      id="quick-add-country"
      label={m.quick_add_field_country()}
      options={countries}
      emptyOption={{ value: '', label: m.quick_add_country_none() }}
      bind:value={form.values.countryCode}
      error={form.errors.countryCode ?? refused.countryCode}
      disabled={quickAdd.isSaving}
      isSearchable
    />
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={submitLabel ?? m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={quickAdd.isSaving}
    />
  {/snippet}
</DrawerShell>
