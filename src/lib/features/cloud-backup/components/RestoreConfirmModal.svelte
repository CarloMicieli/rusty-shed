<script lang="ts">
  /** Asks to type a keyword before a backup replaces the current data. */
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Input } from '#lib/components/ui/input/index.ts';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import * as m from '#lib/paraglide/messages.js';
  import { getToastMessage } from '#lib/shared/domain/index.ts';
  import { getCloudBackupContext } from '../CloudBackupState.svelte';

  interface Props {
    backupId: string;
    backupLabel: string;
    onRestored: () => void;
    open: boolean;
  }

  let { backupId, backupLabel, onRestored, open = $bindable() }: Props = $props();

  const cloud = getCloudBackupContext();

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

    const result = await cloud.restore(backupId);
    isRestoring = false;
    if (!result.ok) {
      errorMessage = getToastMessage(result.error);
      return;
    }

    onRestored();
    open = false;
    confirmationText = '';
  }

  function handleCancel() {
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
