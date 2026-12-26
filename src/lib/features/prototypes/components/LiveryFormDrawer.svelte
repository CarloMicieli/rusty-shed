<script lang="ts">
  import { Portal } from 'bits-ui';
  import { untrack } from 'svelte';
  import Palette from '@lucide/svelte/icons/palette';
  import type { LiveryView } from '#lib/bindings.ts';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
  import { prototypeLibrary } from '../PrototypeLibrary.svelte';
  import { localizedText } from '#lib/utils/localized-text.ts';
  import { isConflict } from '#lib/shared/services/index.ts';
  import CompanySelect from './CompanySelect.svelte';
  import LocalizedFields from '#lib/components/LocalizedFields.svelte';

  interface Props {
    /** The livery to rename; a new one is added when missing */
    livery?: LiveryView | null;
    /** The company that a new livery starts with */
    companyId?: string;
    /** Whether the user may choose another company for a new livery */
    isCompanyFixed?: boolean;
    /** The name that a new livery starts with, in the language in use */
    name?: string;
    onSaved: (livery: LiveryView) => void;
    onClose: () => void;
  }

  const {
    livery = null,
    companyId = '',
    isCompanyFixed = false,
    name = '',
    onSaved,
    onClose
  }: Props = $props();

  const fieldId = $props.id();

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);

  const form = createDrawerForm({
    initial: () =>
      untrack(() => ({
        companyId: livery?.railwayCompanyId ?? companyId,
        names: localizedText(livery ? livery.names : { [getLocale()]: name || null })
      })),
    validate: (values) => ({
      companyId: values.companyId ? undefined : m.formations_validation_company(),
      names: Object.values(values.names).some((text) => text?.trim())
        ? undefined
        : m.liveries_validation_name()
    })
  });

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    // It may be opened from another form
    event?.stopPropagation();
    if (isSaving) return;
    form.touch();
    if (!form.isValid) return;
    isSaving = true;
    saveError = null;
    try {
      const names = $state.snapshot(form.values.names);
      onSaved(
        await (livery
          ? prototypeLibrary.renameLivery(livery.id, names)
          : prototypeLibrary.createLivery(form.values.companyId, names))
      );
    } catch (err) {
      console.error('[Prototypes] Failed to save the livery:', err);
      saveError = isConflict(err)
        ? m.liveries_error_duplicate()
        : `${m.liveries_error_save()}: ${getErrorMessage(normalizeError(err))}`;
    } finally {
      isSaving = false;
    }
  }
</script>

<!-- Outside of the form it may be opened from, as forms can't be nested -->
<Portal>
  <DrawerShell
    open
    onClose={() => !isSaving && onClose()}
    size="md"
    hasChanges={form.isDirty}
    labelledby="{fieldId}-title"
    error={saveError}
  >
    {#snippet header({ requestClose })}
      <DrawerHeader
        id="{fieldId}-title"
        title={livery ? m.liveries_edit() : m.liveries_add()}
        subtitle={m.liveries_form_hint()}
        icon={Palette}
        onClose={requestClose}
        disabled={isSaving}
      />
    {/snippet}

    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <CompanySelect
        id="{fieldId}-company"
        bind:value={form.values.companyId}
        error={form.errors.companyId}
        disabled={isSaving || livery !== null || isCompanyFixed}
      />
      <div class="space-y-2">
        <LocalizedFields
          id="{fieldId}-name"
          label={m.prototypes_section_texts()}
          bind:value={form.values.names}
          error={form.errors.names}
          disabled={isSaving}
          required
        />
        <p class="text-xs text-muted-foreground">{m.prototypes_texts_hint()}</p>
      </div>
    </form>

    {#snippet footer({ requestClose })}
      <DrawerFooter
        cancelLabel={m.common_cancel()}
        submitLabel={m.common_save()}
        onCancel={requestClose}
        onSubmit={() => void handleSubmit()}
        submitting={isSaving}
      />
    {/snippet}
  </DrawerShell>
</Portal>
