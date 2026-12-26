<script lang="ts">
  /** Connects a Google Drive account and restores one of its backups. */
  import {
    BackupList,
    getCloudBackupController,
    GoogleConnectButton,
    RestoreConfirmModal
  } from '#lib/features/cloud-backup/index.ts';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    onRestored: () => void;
  }

  const { onRestored }: Props = $props();

  const controller = getCloudBackupController();

  let restoreOpen = $state(false);
  let toRestore = $state.raw<{ id: string; label: string } | null>(null);

  function handleRestoreClick(backupId: string) {
    const backup = controller.backups.find(({ id }) => id === backupId);
    if (!backup) return;
    toRestore = { id: backup.id, label: backup.label };
    restoreOpen = true;
  }
</script>

<div class="space-y-4">
  {#if controller.error}
    <p
      class="rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm break-words"
      role="alert"
    >
      {controller.error}
    </p>
  {/if}

  {#if controller.isConnected}
    <div class="flex flex-wrap items-center justify-between gap-2">
      <p class="min-w-0 text-sm font-medium break-words">
        {m.cloud_backup_connected_as({ email: controller.userEmail ?? '' })}
      </p>
      <GoogleConnectButton />
    </div>
    <div class="border-t border-border pt-4">
      <BackupList onRestore={handleRestoreClick} />
    </div>
  {:else}
    <p class="text-sm text-muted-foreground">{m.cloud_backup_backups_connect_prompt()}</p>
    <GoogleConnectButton class="w-full sm:w-auto" />
  {/if}
</div>

{#if toRestore}
  <RestoreConfirmModal
    bind:open={restoreOpen}
    backupId={toRestore.id}
    backupLabel={toRestore.label}
    onConfirm={onRestored}
  />
{/if}
