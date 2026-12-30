<script lang="ts">
  import * as m from '#lib/paraglide/messages.js';
  import { Button } from '#lib/components/index.ts';
  import { DrawerInput } from '#lib/components/drawer/index.ts';
  import SearchableSelect from '#lib/components/SearchableSelect.svelte';
  import { quickAddFormSchema } from '#lib/schemas/quick-add-form.ts';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
  import { countryOptions, isCountryCode } from '#lib/utils/countries.ts';
  import { QuickAddState } from './QuickAddState.svelte';
  import type { QuickAddEntity, QuickAddMode, QuickAddTarget, QuickAddValues } from './types';

  interface Props {
    target: QuickAddTarget;
    mode?: QuickAddMode;
    existingNames: string[];
    initialValues?: Partial<QuickAddValues>;
    submitLabel?: string;
    /** Saves the values, instead of creating what they describe */
    onSubmit?: (values: QuickAddValues) => Promise<SafeResult<QuickAddEntity>>;
    onSuccess: (entity: QuickAddEntity) => void;
    onCancel: () => void;
    onDirtyChange?: (dirty: boolean) => void;
  }

  let {
    target,
    mode = 'QUICK',
    existingNames,
    initialValues = {},
    submitLabel,
    onSubmit,
    onSuccess,
    onCancel,
    onDirtyChange
  }: Props = $props();

  const quickAdd = new QuickAddState();

  let name = $derived(initialValues.name ?? '');
  let websiteUrl = $derived(initialValues.websiteUrl ?? '');
  let countryCode = $derived((initialValues.countryCode ?? '').trim().toUpperCase());
  let saveError = $state<string | null>(null);
  let nameError = $state<string | null>(null);
  let websiteError = $state<string | null>(null);
  let countryError = $state<string | null>(null);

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

  const countries = $derived.by(() => {
    const known = countryOptions(getLocale());
    const stored = (initialValues.countryCode ?? '').trim().toUpperCase();
    // Free text was accepted once: what is stored stays visible until a country replaces it
    return stored === '' || isCountryCode(stored)
      ? known
      : [{ value: stored, label: stored }, ...known];
  });

  const normalizedName = $derived(name.trim().toLowerCase());
  const isDuplicate = $derived(
    normalizedName.length > 0 &&
      existingNames.some((entry) => entry.trim().toLowerCase() === normalizedName)
  );
  const isDirty = $derived(
    name.trim().length > 0 || websiteUrl.trim().length > 0 || countryCode.length > 0
  );

  $effect(() => {
    onDirtyChange?.(isDirty);
  });

  const canSave = $derived(name.trim().length > 0 && !isDuplicate && !quickAdd.isSaving);

  /** Tells next to its field that a name or a country was refused, and otherwise below the form */
  function showFailure({ kind, fields }: NormalizedError) {
    if (fields?.name === 'error_name_without_letters_or_digits') {
      nameError = m.quick_add_name_symbols_only();
    } else if (fields?.countryCode) {
      countryError = m.quick_add_country_unknown();
    } else {
      // The id comes from the name: different names can clash, e.g. "My Shop" and "My-Shop"
      saveError =
        kind === 'conflict'
          ? m.quick_add_name_conflict({ entity: entityLabel })
          : m.quick_add_save_failed();
    }
  }

  async function handleSave() {
    nameError = null;
    websiteError = null;
    countryError = null;
    saveError = null;

    const values: QuickAddValues = { name, websiteUrl, countryCode };
    const validation = quickAddFormSchema.safeParse(values);
    if (!validation.success) {
      const { fieldErrors } = validation.error.flatten();
      nameError = fieldErrors.name?.[0] ?? null;
      websiteError = fieldErrors.websiteUrl?.[0] ?? null;
      countryError = fieldErrors.countryCode?.[0] ?? null;
      return;
    }

    const result = await quickAdd.save(target, values, onSubmit);
    if (result.ok) onSuccess(result.data);
    else showFailure(result.error);
  }

  function handleCancel() {
    onCancel();
  }
</script>

<div class="space-y-4" data-form-mode={mode}>
  <div class="space-y-1">
    <label for="quick-add-name" class="text-xs tracking-wider text-muted-foreground uppercase">
      {m.quick_add_field_name()}
    </label>
    <DrawerInput
      id="quick-add-name"
      type="text"
      placeholder={m.quick_add_name_placeholder()}
      value={name}
      oninput={(event) => (name = (event.currentTarget as HTMLInputElement).value)}
      aria-invalid={nameError ? 'true' : undefined}
      aria-describedby={nameError ? 'quick-add-name-error' : undefined}
    />
    {#if nameError}
      <p id="quick-add-name-error" class="text-xs text-destructive" role="alert">
        {nameError}
      </p>
    {/if}
  </div>

  {#if target !== 'railwayCompany'}
    <div class="space-y-1">
      <label for="quick-add-website" class="text-xs tracking-wider text-muted-foreground uppercase">
        {m.quick_add_field_website()}
      </label>
      <DrawerInput
        id="quick-add-website"
        type="text"
        placeholder={m.quick_add_website_placeholder()}
        value={websiteUrl}
        oninput={(event) => (websiteUrl = (event.currentTarget as HTMLInputElement).value)}
        aria-invalid={websiteError ? 'true' : undefined}
        aria-describedby={websiteError ? 'quick-add-website-error' : undefined}
      />
      {#if websiteError}
        <p id="quick-add-website-error" class="text-xs text-destructive" role="alert">
          {websiteError}
        </p>
      {/if}
    </div>
  {/if}

  <div class="space-y-1">
    <label for="quick-add-country" class="text-xs tracking-wider text-muted-foreground uppercase">
      {m.quick_add_field_country()}
    </label>
    <SearchableSelect
      id="quick-add-country"
      options={countries}
      emptyOption={{ value: '', label: m.quick_add_country_none() }}
      bind:value={countryCode}
      contentClass="z-[115]"
      aria-invalid={countryError ? 'true' : undefined}
      aria-describedby={countryError ? 'quick-add-country-error' : undefined}
    />
    {#if countryError}
      <p id="quick-add-country-error" class="text-xs text-destructive" role="alert">
        {countryError}
      </p>
    {/if}
  </div>

  {#if isDuplicate}
    <p class="text-warning text-xs">
      {m.quick_add_duplicate_warning({ entity: entityLabel })}
    </p>
  {/if}

  {#if saveError}
    <p class="text-xs text-destructive" role="alert">{saveError}</p>
  {/if}

  <div class="flex items-center justify-end gap-2 pt-2">
    <Button
      type="button"
      variant="outline"
      class="rounded-sm border-border bg-background tracking-widest text-foreground uppercase"
      onclick={handleCancel}
    >
      {m.quick_add_cancel()}
    </Button>
    <Button
      type="button"
      class="variant-steampunk-lever rounded-sm bg-primary font-bebas tracking-widest text-primary-foreground uppercase shadow-[2px_2px_0px_0px_rgba(0,0,0,0.2)] hover:bg-primary/90"
      onclick={handleSave}
      disabled={!canSave}
    >
      {quickAdd.isSaving ? m.settings_saving_button() : (submitLabel ?? m.quick_add_save())}
    </Button>
  </div>
</div>
