<script lang="ts">
  import BookOpen from '@lucide/svelte/icons/book-open';
  import type { FormationSource, SourceContent } from '#lib/bindings.ts';
  import {
    DrawerFooter,
    DrawerHeader,
    DrawerShell,
    FormInput
  } from '#lib/components/drawer/index.ts';
  import { createDrawerForm } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import { Textarea } from '#lib/components/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
  import { isWebLink } from '../utils/web-link';

  interface Props {
    formationName: string;
    /** The source to edit, or null for a new one */
    source: FormationSource | null;
    /** The drawer stays open, with the reason, when it wasn't saved */
    onSave: (args: SourceContent) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { formationName, source, onSave, onClose }: Props = $props();

  // The limits of the backend
  const MAX_TITLE_LENGTH = 200;
  const MAX_LINK_LENGTH = 2000;
  const MAX_NOTE_LENGTH = 500;

  let isSubmitting = $state(false);
  let error = $state<string | null>(null);

  const form = createDrawerForm({
    initial: () => ({
      title: source?.title ?? '',
      link: source?.link ?? '',
      note: source?.note ?? ''
    }),
    validate: ({ title, link }) => ({
      title: title.trim() ? undefined : m.formations_validation_source_title(),
      link:
        link.trim() === '' || isWebLink(link.trim())
          ? undefined
          : m.formations_validation_source_link()
    })
  });

  async function handleSubmit() {
    if (isSubmitting) return;
    form.touch();
    if (!form.isValid) return;
    const { title, link, note } = form.values;
    isSubmitting = true;
    error = null;
    const result = await onSave({
      title: title.trim(),
      link: link.trim() || null,
      note: note.trim() || null
    });
    isSubmitting = false;
    if (result.ok) onClose();
    else error = getErrorMessage(result.error);
  }
</script>

<DrawerShell
  open
  {onClose}
  {error}
  size="md"
  hasChanges={form.isDirty}
  labelledby="source-drawer-title"
>
  {#snippet header({ requestClose })}
    <DrawerHeader
      id="source-drawer-title"
      title={source ? m.formations_edit_source() : m.formations_add_source()}
      subtitle={formationName}
      icon={BookOpen}
      onClose={requestClose}
    />
  {/snippet}

  <form
    class="space-y-6"
    novalidate
    onsubmit={(event) => {
      event.preventDefault();
      void handleSubmit();
    }}
  >
    <!-- Lets Enter submit the form; the visible button is in the footer -->
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>

    <FormInput
      id="source-title"
      label={m.formations_source_title()}
      placeholder={m.formations_source_title_placeholder()}
      required
      maxLength={MAX_TITLE_LENGTH}
      bind:value={form.values.title}
      error={form.errors.title}
    />
    <FormInput
      id="source-link"
      label={m.formations_source_link()}
      type="url"
      placeholder="https://"
      maxLength={MAX_LINK_LENGTH}
      bind:value={form.values.link}
      error={form.errors.link}
    />
    <div class="space-y-1">
      <label for="source-note" class="text-[10px] font-bold text-muted-foreground uppercase">
        {m.formations_place_note()}
      </label>
      <Textarea
        id="source-note"
        rows={3}
        maxlength={MAX_NOTE_LENGTH}
        bind:value={form.values.note}
      />
    </div>
  </form>

  {#snippet footer({ requestClose })}
    <DrawerFooter
      cancelLabel={m.common_cancel()}
      submitLabel={m.common_save()}
      onCancel={requestClose}
      onSubmit={() => void handleSubmit()}
      submitting={isSubmitting}
    />
  {/snippet}
</DrawerShell>
