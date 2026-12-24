<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';
  import { Button } from '$lib/components';
  import { DrawerInput } from '$lib/components/drawer';
  import { commands, type Manufacturer, type Seller } from '$lib/bindings';
  import { quickAddFormSchema, type QuickAddFormValues } from '$lib/schemas/quick-add-form';
  import { normalizeError } from '$lib/services';
  import type { QuickAddMode, QuickAddTarget } from './types';

  interface Props {
    target: QuickAddTarget;
    mode?: QuickAddMode;
    existingNames: string[];
    initialValues?: Partial<QuickAddFormState>;
    submitLabel?: string;
    onSubmit?: (values: QuickAddFormState) => Promise<Manufacturer | Seller>;
    onSuccess: (entity: Manufacturer | Seller) => void;
    onCancel: () => void;
    onError?: (message: string) => void;
    onDirtyChange?: (dirty: boolean) => void;
  }

  interface QuickAddFormState {
    name: string;
    websiteUrl: string;
    countryCode: string;
    notes: string;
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
    onError,
    onDirtyChange
  }: Props = $props();

  let name = $derived(initialValues.name ?? '');
  let websiteUrl = $derived(initialValues.websiteUrl ?? '');
  let countryCode = $derived(initialValues.countryCode ?? '');
  let notes = $derived(initialValues.notes ?? '');
  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  let fieldError = $state<string | null>(null);
  let nameError = $state<string | null>(null);
  let countryError = $state<string | null>(null);

  const entityLabel = $derived.by(() => {
    switch (target) {
      case 'manufacturer':
        return m.quick_add_entity_manufacturer();
      case 'buyer':
        return m.quick_add_entity_buyer();
      default:
        return m.quick_add_entity_seller();
    }
  });

  const normalizedName = $derived(name.trim().toLowerCase());
  const isDuplicate = $derived(
    normalizedName.length > 0 &&
      existingNames.some((entry) => entry.trim().toLowerCase() === normalizedName)
  );
  const isDirty = $derived(
    name.trim().length > 0 ||
      websiteUrl.trim().length > 0 ||
      countryCode.trim().length > 0 ||
      notes.trim().length > 0
  );

  $effect(() => {
    onDirtyChange?.(isDirty);
  });

  const canSave = $derived(name.trim().length > 0 && !isDuplicate && !isSaving);

  /**
   * Saves the entity. A name or a country that the backend refuses is reported next to its field
   * and gives `null`; any other failure is thrown.
   */
  async function saveEntity(
    request: Promise<Manufacturer | Seller>
  ): Promise<Manufacturer | Seller | null> {
    try {
      return await request;
    } catch (error) {
      const refused = normalizeError(error).fields;
      if (refused?.name === 'error_name_without_letters_or_digits') {
        nameError = m.quick_add_name_symbols_only();
      } else if (refused?.countryCode) {
        countryError = m.quick_add_country_unknown();
      } else {
        throw error;
      }
      return null;
    }
  }

  async function handleSave() {
    fieldError = null;
    nameError = null;
    countryError = null;
    saveError = null;

    const payload: QuickAddFormValues = {
      name,
      websiteUrl,
      countryCode
    };

    const validation = quickAddFormSchema.safeParse(payload);
    if (!validation.success) {
      const issue = validation.error.issues[0];
      if (issue?.path[0] === 'countryCode') {
        countryError = issue.message;
      } else {
        fieldError = issue?.message ?? m.quick_add_name_required();
      }
      return;
    }

    isSaving = true;
    try {
      if (onSubmit) {
        const entity = await saveEntity(onSubmit({ name, websiteUrl, countryCode, notes }));
        if (entity) onSuccess(entity);
        return;
      }

      if (target === 'manufacturer') {
        const result = await saveEntity(
          commands.createManufacturer({
            name: name.trim(),
            websiteUrl: websiteUrl.trim() || null,
            countryCode: countryCode.trim().toUpperCase() || null
          })
        );
        if (result) onSuccess(result);
        return;
      } else {
        const result = await saveEntity(
          commands.createSeller({
            name: name.trim(),
            sellerType: 'SHOP',
            email: null,
            phone: null,
            websiteUrl: websiteUrl.trim() || null,
            streetAddress: null,
            extendedAddress: null,
            city: null,
            stateRegion: null,
            postalCode: null,
            countryCode: countryCode.trim().toUpperCase() || null
          })
        );
        if (result) onSuccess(result);
        return;
      }
    } catch (error) {
      // The id comes from the name: different names can clash, e.g. "My Shop" and "My-Shop"
      const message =
        normalizeError(error).kind === 'conflict'
          ? m.quick_add_name_conflict({ entity: entityLabel })
          : m.quick_add_save_failed();
      saveError = message;
      onError?.(message);
    } finally {
      isSaving = false;
    }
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
      aria-invalid={nameError || fieldError ? 'true' : undefined}
      aria-describedby={nameError ? 'quick-add-name-error' : undefined}
    />
    {#if nameError}
      <p id="quick-add-name-error" class="text-xs text-destructive" role="alert">
        {nameError}
      </p>
    {/if}
  </div>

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
    />
  </div>

  <div class="space-y-1">
    <label for="quick-add-country" class="text-xs tracking-wider text-muted-foreground uppercase">
      {m.quick_add_field_country()}
    </label>
    <DrawerInput
      id="quick-add-country"
      type="text"
      maxLength={2}
      placeholder={m.quick_add_country_placeholder()}
      class="uppercase"
      value={countryCode}
      oninput={(event) => (countryCode = (event.currentTarget as HTMLInputElement).value)}
      aria-invalid={countryError ? 'true' : undefined}
      aria-describedby={countryError ? 'quick-add-country-error' : undefined}
    />
    {#if countryError}
      <p id="quick-add-country-error" class="text-xs text-destructive" role="alert">
        {countryError}
      </p>
    {/if}
  </div>

  {#if mode === 'FULL'}
    <div class="space-y-1">
      <label for="quick-add-notes" class="text-xs tracking-wider text-muted-foreground uppercase">
        {m.settings_library_field_notes()}
      </label>
      <textarea
        id="quick-add-notes"
        class="min-h-20 w-full rounded-sm border border-border bg-background px-3 py-2 text-sm"
        placeholder={m.settings_library_notes_placeholder()}
        value={notes}
        oninput={(event) => (notes = (event.currentTarget as HTMLTextAreaElement).value)}
      ></textarea>
    </div>
  {/if}

  {#if isDuplicate}
    <p class="text-warning text-xs">
      {m.quick_add_duplicate_warning({ entity: entityLabel })}
    </p>
  {/if}

  {#if fieldError}
    <p class="text-xs text-destructive">{fieldError}</p>
  {/if}

  {#if saveError}
    <p class="text-xs text-destructive">{saveError}</p>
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
      {isSaving ? m.settings_saving_button() : (submitLabel ?? m.quick_add_save())}
    </Button>
  </div>
</div>
