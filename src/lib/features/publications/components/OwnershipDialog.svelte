<script lang="ts">
  import { untrack } from 'svelte';
  import type { Ownership, PublicationStatus, PublicationView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toOwnership } from '#lib/schemas/publication-forms.ts';
  import { publicationTitle } from '../utils/publications';
  import OwnershipFields from './OwnershipFields.svelte';

  interface Props {
    item: PublicationView;
    /** The status it gets, which may be the one it has */
    status: PublicationStatus;
    /** Rejects when the status could not be saved */
    onSave: (ownership: Ownership | null) => Promise<void>;
    onClose: () => void;
  }

  const { item, status, onSave, onClose }: Props = $props();

  let acquiredAt = $state(untrack(() => item.ownership?.acquiredAt ?? null));
  let notes = $state(untrack(() => item.ownership?.notes ?? ''));
  let isSaving = $state(false);
  let error = $state<string | null>(null);

  const title = $derived(
    item.ownership?.status !== status
      ? m.publications_mark_owned()
      : status === 'OWNED'
        ? m.publications_edit_owned()
        : m.publications_edit_wanted()
  );

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (isSaving) return;
    isSaving = true;
    error = null;
    try {
      await onSave(toOwnership({ status, acquiredAt, notes }));
      onClose();
    } catch (err) {
      console.error('[Publications] Failed to save the status:', err);
      error = m.publications_error_status();
    } finally {
      isSaving = false;
    }
  }
</script>

<Dialog.Root open onOpenChange={(open) => !open && onClose()}>
  <Dialog.Content class="sm:max-w-md">
    <Dialog.Header>
      <Dialog.Title>{title}</Dialog.Title>
      <Dialog.Description>{publicationTitle(item.publication)}</Dialog.Description>
    </Dialog.Header>
    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <OwnershipFields {status} bind:acquiredAt bind:notes disabled={isSaving} />
      {#if error}<p class="text-sm text-destructive" role="alert">{error}</p>{/if}
      <div class="flex justify-end gap-3">
        <Button type="button" variant="ghost" class="h-11 md:h-9" onclick={onClose}>
          {m.common_cancel()}
        </Button>
        <Button type="submit" class="h-11 md:h-9" disabled={isSaving}>{m.common_save()}</Button>
      </div>
    </form>
  </Dialog.Content>
</Dialog.Root>
