<script lang="ts">
  import { Portal } from 'bits-ui';
  import { untrack } from 'svelte';
  import Palette from '@lucide/svelte/icons/palette';
  import type { LiveryView } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { getPrototypeLibrary } from '../PrototypeLibrary.svelte';
  import { localizedText } from '#lib/utils/localized-text.ts';
  import CompanySelect from './CompanySelect.svelte';
  import LocalizedFields from '#lib/components/LocalizedFields.svelte';

  const prototypeLibrary = getPrototypeLibrary();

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

  async function handleSubmit() {
    if (isSaving) return;
    form.touch();
    if (!form.isValid) return;
    isSaving = true;
    saveError = null;
    const names = $state.snapshot(form.values.names);
    const result = await (livery
      ? prototypeLibrary.renameLivery(livery.id, names)
      : prototypeLibrary.createLivery(form.values.companyId, names));
    isSaving = false;
    if (result.ok) {
      onSaved(result.data);
      return;
    }
    saveError =
      result.error.kind === 'conflict'
        ? m.liveries_error_duplicate()
        : `${m.liveries_error_save()}: ${getErrorMessage(result.error)}`;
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

    <DrawerForm class="space-y-6" onSubmit={handleSubmit}>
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
    </DrawerForm>

    {#snippet footer({ requestClose })}
      <DrawerFooter
        cancelLabel={m.common_cancel()}
        submitLabel={m.common_save()}
        onCancel={requestClose}
        submitting={isSaving}
      />
    {/snippet}
  </DrawerShell>
</Portal>
