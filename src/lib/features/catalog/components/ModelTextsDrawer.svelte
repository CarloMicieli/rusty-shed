<script lang="ts">
  import { onMount } from 'svelte';
  import Languages from '@lucide/svelte/icons/languages';
  import type { RailwayModelId } from '#lib/bindings.ts';
  import LocalizedFields from '#lib/components/LocalizedFields.svelte';
  import {
    DrawerFooter,
    DrawerForm,
    DrawerHeader,
    DrawerShell
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { isDescriptionTooLong, LANGUAGES, localizedText } from '#lib/utils/localized-text.ts';

  import { ModelTexts } from '../ModelTexts.svelte';

  interface Props {
    railwayModelId: RailwayModelId;
    onSaved: () => Promise<void> | void;
    onClose: () => void;
  }

  const { railwayModelId, onSaved, onClose }: Props = $props();

  const fieldId = $props.id();
  const texts = new ModelTexts();

  let isLoaded = $state(false);
  let hasFailed = $state(false);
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

  onMount(() => void load());

  async function load() {
    hasFailed = false;
    const result = await texts.load(railwayModelId);
    if (!result.ok || !result.data) {
      hasFailed = true;
      return;
    }
    const { description, details } = result.data;
    form.reset({ description: localizedText(description), details: localizedText(details) });
    isLoaded = true;
  }

  async function handleSubmit() {
    if (isSaving || !isLoaded) return;
    form.touch();
    if (!form.isValid) return;
    isSaving = true;
    error = null;
    const { description, details } = $state.snapshot(form.values);
    const result = await texts.save({ railwayModelId, description, details });
    isSaving = false;
    if (!result.ok) {
      error = `${m.model_texts_error_save()}: ${getErrorMessage(result.error)}`;
      return;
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

  <DrawerForm
    isLoading={!isLoaded && !hasFailed}
    {hasFailed}
    failureMessage={m.model_texts_error_load()}
    onRetry={() => void load()}
    class="space-y-6"
    onSubmit={handleSubmit}
  >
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
  </DrawerForm>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      submitting={isSaving}
      disabled={!isLoaded}
    />
  {/snippet}
</DrawerShell>
