<script lang="ts">
  import { untrack } from 'svelte';
  import type { Ownership, PublicationStatus, PublicationView } from '#lib/bindings.ts';
  import { Button } from '#lib/components/index.ts';
  import * as Dialog from '#lib/components/ui/dialog/index.ts';
  import FormDialog from '#lib/components/FormDialog.svelte';
  import { trackChanges } from '#lib/components/drawer/createDrawerForm.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toOwnership } from '../schemas/publication-forms';
  import type { SafeResult } from '#lib/shared/domain/index.ts';
  import { publicationTitle } from '../utils/publications';
  import OwnershipFields from './OwnershipFields.svelte';

  interface Props {
    item: PublicationView;
    /** The status it gets, which may be the one it has */
    status: PublicationStatus;
    onSave: (ownership: Ownership | null) => Promise<SafeResult<unknown>>;
    onClose: () => void;
  }

  const { item, status, onSave, onClose }: Props = $props();

  let acquiredAt = $state(untrack(() => item.ownership?.acquiredAt ?? null));
  let notes = $state(untrack(() => item.ownership?.notes ?? ''));
  const changes = trackChanges(() => ({ acquiredAt, notes }));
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
    const result = await onSave(toOwnership({ status, acquiredAt, notes }));
    isSaving = false;
    if (result.ok) onClose();
    else error = m.publications_error_status();
  }
</script>

<FormDialog hasChanges={changes.hasChanges} isBusy={isSaving} {onClose} class="sm:max-w-md">
  {#snippet children({ requestClose })}
    <Dialog.Header>
      <Dialog.Title>{title}</Dialog.Title>
      <Dialog.Description>{publicationTitle(item.publication)}</Dialog.Description>
    </Dialog.Header>
    <form class="space-y-6" novalidate onsubmit={handleSubmit}>
      <OwnershipFields {status} bind:acquiredAt bind:notes disabled={isSaving} />
      {#if error}<p class="text-sm text-destructive" role="alert">{error}</p>{/if}
      <div class="flex justify-end gap-3">
        <Button
          type="button"
          variant="ghost"
          class="h-11 md:h-9"
          disabled={isSaving}
          onclick={requestClose}
        >
          {m.common_cancel()}
        </Button>
        <Button type="submit" class="h-11 md:h-9" disabled={isSaving}>{m.common_save()}</Button>
      </div>
    </form>
  {/snippet}
</FormDialog>
