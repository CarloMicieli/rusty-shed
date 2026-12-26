<script lang="ts">
  /** Asks to type a keyword before a backup replaces the current data. */
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Input } from '#lib/components/ui/input/index.ts';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { getCloudBackupController } from '../controllers/cloudBackup.svelte';
  import { normalizeError } from '#lib/shared/services/TauriAdapter.ts';
  import * as m from '#lib/paraglide/messages.js';

  /**
   * Props for the restore confirmation modal
   */
  interface Props {
    /** ID of the backup to restore */
    backupId: string;
    /** Label/description of the backup */
    backupLabel: string;
    /** Callback when user confirms the restore */
    onConfirm?: () => void;
    /** Callback when user cancels the restore */
    onCancel?: () => void;
    /** Whether the modal is open (bindable) */
    open?: boolean;
  }

  let { backupId, backupLabel, onConfirm, onCancel, open = $bindable(false) }: Props = $props();

  const controller = getCloudBackupController();

  const confirmationKeyword = m.cloud_backup_restore_confirm_keyword();

  let confirmationText = $state('');
  let isRestoring = $state(false);
  let errorMessage = $state<string | null>(null);

  let isValid = $derived(confirmationText === confirmationKeyword);

  async function handleConfirm(event: SubmitEvent) {
    event.preventDefault();
    if (isRestoring) return;
    if (!isValid) {
      errorMessage = m.cloud_backup_restore_confirm_error({ keyword: confirmationKeyword });
      return;
    }

    isRestoring = true;
    errorMessage = null;

    try {
      await controller.restoreBackup(backupId, confirmationText);

      onConfirm?.();

      // Reset state
      open = false;
      confirmationText = '';
    } catch (err) {
      errorMessage = normalizeError(err).message;
    } finally {
      isRestoring = false;
    }
  }

  function handleCancel() {
    onCancel?.();
    open = false;
    confirmationText = '';
    errorMessage = null;
  }
</script>

<AlertDialog.Root bind:open={() => open, (next) => !next && !isRestoring && handleCancel()}>
  <AlertDialog.Content>
    <form class="grid gap-4" onsubmit={handleConfirm}>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.cloud_backup_restore_confirm_title()}</AlertDialog.Title>
        <AlertDialog.Description>
          {m.cloud_backup_restore_confirm_intro()}
          <strong class="text-foreground">{backupLabel}</strong>
        </AlertDialog.Description>
      </AlertDialog.Header>

      <div class="rounded-md border border-destructive/50 bg-destructive/10 p-3 text-sm">
        <p class="font-semibold">{m.cloud_backup_restore_warning_title()}</p>
        <ul class="mt-1 list-inside list-disc space-y-1">
          <li>{m.cloud_backup_restore_warning_replace()}</li>
          <li>{m.cloud_backup_restore_warning_backup()}</li>
          <li>{m.cloud_backup_restore_warning_reload()}</li>
        </ul>
      </div>

      <div class="space-y-2">
        <label for="restore-confirmation" class="text-sm">
          {m.cloud_backup_restore_confirm_prompt({ keyword: confirmationKeyword })}
        </label>
        <Input
          id="restore-confirmation"
          bind:value={confirmationText}
          placeholder={m.cloud_backup_restore_confirm_placeholder({ keyword: confirmationKeyword })}
          disabled={isRestoring}
          autocomplete="off"
        />
      </div>

      {#if errorMessage}
        <p class="text-sm break-words" role="alert">{errorMessage}</p>
      {/if}

      <AlertDialog.Footer>
        <Button type="button" variant="outline" onclick={handleCancel} disabled={isRestoring}>
          {m.common_cancel()}
        </Button>
        <Button type="submit" variant="destructive" disabled={!isValid || isRestoring}>
          {#if isRestoring}
            <Loader2 class="animate-spin" aria-hidden="true" />
            {m.cloud_backup_restoring()}
          {:else}
            {m.cloud_backup_restore()}
          {/if}
        </Button>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
