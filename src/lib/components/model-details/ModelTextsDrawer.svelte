<script lang="ts">
  import { onMount } from 'svelte';
  import Languages from '@lucide/svelte/icons/languages';
  import { commands, type RailwayModelId } from '#lib/bindings.ts';
  import LocalizedFields from '#lib/components/LocalizedFields.svelte';
  import { DrawerFooter, DrawerHeader, DrawerShell } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
  import { isDescriptionTooLong, LANGUAGES, localizedText } from '#lib/utils/localized-text.ts';

  interface Props {
    railwayModelId: RailwayModelId;
    onSaved: () => Promise<void> | void;
    onClose: () => void;
  }

  const { railwayModelId, onSaved, onClose }: Props = $props();

  const fieldId = $props.id();

  let isLoaded = $state(false);
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  const form = createDrawerForm({
    initial: () => ({ description: localizedText(), details: localizedText() }),
    validate: ({ description }) => ({ description: descriptionError(description) })
  });

  function descriptionError(description: ReturnType<typeof localizedText>): string | undefined {
    const texts = LANGUAGES.map((language) => description[language]?.trim() ?? '');
    if (texts.every((text) => text === '')) return m.model_texts_validation_description();
    if (texts.some(isDescriptionTooLong)) {
      return m.add_model_validation_description_length();
    }
  }

  onMount(async () => {
    try {
      const texts = await commands.getRailwayModelTranslations(railwayModelId);
      if (!texts) throw new Error(`${railwayModelId} not found`);
      form.reset({
        description: localizedText(texts.description),
        details: localizedText(texts.details)
      });
      isLoaded = true;
    } catch (err) {
      console.error('Failed to load the model texts:', err);
      error = m.model_texts_error_load();
    }
  });

  async function handleSubmit(event?: SubmitEvent) {
    event?.preventDefault();
    if (isSaving || !isLoaded) return;
    form.touch();
    if (!form.isValid) return;
    isSaving = true;
    error = null;
    try {
      const { description, details } = $state.snapshot(form.values);
      await commands.updateRailwayModelTexts({ railwayModelId, description, details });
    } catch (err) {
      console.error('Failed to save the model texts:', err);
      error = `${m.model_texts_error_save()}: ${getErrorMessage(normalizeError(err))}`;
      return;
    } finally {
      isSaving = false;
    }
    onClose();
    await onSaved();
  }
</script>

<DrawerShell
  open
  onClose={() => !isSaving && onClose()}
  size="lg"
  hasChanges={form.isDirty}
  labelledby="{fieldId}-title"
  {error}
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="{fieldId}-title"
      title={m.model_texts_title()}
      subtitle={m.prototypes_texts_hint()}
      icon={Languages}
      onClose={requestClose}
      disabled={isSaving}
    />
  {/snippet}

  {#if isLoaded}
    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <!-- Lets Enter submit the form, as the footer is outside of it -->
      <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
      <LocalizedFields
        id="{fieldId}-description"
        label={m.railway_model_field_description()}
        bind:value={form.values.description}
        error={form.errors.description}
        disabled={isSaving}
        required
      />
      <LocalizedFields
        id="{fieldId}-details"
        label={m.railway_model_field_details()}
        bind:value={form.values.details}
        disabled={isSaving}
        multiline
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
      disabled={!isLoaded}
    />
  {/snippet}
</DrawerShell>
