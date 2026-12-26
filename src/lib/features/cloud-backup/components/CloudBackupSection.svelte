<script lang="ts">
  /** Google Drive backup: the account, backing up now, and the backups to restore from. */
  import X from '@lucide/svelte/icons/x';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';
  import { getCloudBackupController } from '../controllers/cloudBackup.svelte';
  import BackupList from './BackupList.svelte';
  import ConnectivityIndicator from './ConnectivityIndicator.svelte';
  import GoogleConnectButton from './GoogleConnectButton.svelte';
  import RestoreConfirmModal from './RestoreConfirmModal.svelte';
  import SyncButton from './SyncButton.svelte';

  const controller = getCloudBackupController();

  let restoreOpen = $state(false);
  let toRestore = $state.raw<{ id: string; label: string } | null>(null);

  const lastSync = $derived(
    controller.lastSyncAt
      ? m.cloud_backup_last_sync({
          timestamp: new Intl.DateTimeFormat(regionalManager.locale, {
            dateStyle: 'medium',
            timeStyle: 'short'
          }).format(new Date(controller.lastSyncAt))
        })
      : m.cloud_backup_never_synced()
  );

  function handleRestoreClick(backupId: string) {
    const backup = controller.backups.find(({ id }) => id === backupId);
    if (!backup) return;
    toRestore = { id: backup.id, label: backup.label };
    restoreOpen = true;
  }

  function handleRestored() {
    toaster.success({
      title: m.cloud_backup_restore_success(),
      description: m.cloud_backup_restore_reload_notice()
    });
    // Leave the time to read the toast
    setTimeout(() => window.location.reload(), 1000);
  }
</script>

<section
  aria-labelledby="cloud-backup-title"
  class="rounded-lg border border-border bg-card p-4 md:p-6"
>
  <div class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2">
    <div>
      <h2 id="cloud-backup-title" class="text-xl font-semibold">{m.cloud_backup_title()}</h2>
      <p class="text-sm text-muted-foreground">{m.cloud_backup_subtitle()}</p>
    </div>
    <ConnectivityIndicator />
  </div>

  {#if controller.error}
    <div
      class="mt-4 flex items-start gap-3 rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm"
      role="alert"
    >
      <p class="min-w-0 flex-1 break-words">{controller.error}</p>
      <button
        type="button"
        class="cursor-pointer rounded-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
        aria-label={m.common_dismiss()}
        onclick={() => controller.clearError()}
      >
        <X size={18} aria-hidden="true" />
      </button>
    </div>
  {/if}

  {#if controller.isConnected}
    <div
      class="mt-4 flex flex-col gap-4 border-t border-border pt-4 md:flex-row md:items-center md:justify-between"
    >
      <div class="min-w-0">
        <p class="font-medium break-words">
          {m.cloud_backup_connected_as({ email: controller.userEmail ?? '' })}
        </p>
        <p class="text-sm text-muted-foreground">{lastSync}</p>
      </div>
      <div class="flex gap-2">
        <GoogleConnectButton />
        <SyncButton class="flex-1 md:flex-none" />
      </div>
    </div>

    {#if controller.isSyncing}
      <div class="mt-4 space-y-2">
        <div
          class="h-2 overflow-hidden rounded-full bg-muted"
          role="progressbar"
          aria-label={m.cloud_backup_syncing()}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(controller.syncProgress)}
        >
          <div
            class="h-full bg-primary transition-[width] duration-300"
            style:width="{controller.syncProgress}%"
          ></div>
        </div>
        <p class="text-sm text-muted-foreground">{controller.syncStatusMessage}</p>
      </div>
    {:else if controller.syncStatusMessage && controller.syncProgress === 100}
      <p class="mt-4 text-sm" role="status">{controller.syncStatusMessage}</p>
    {/if}

    <div class="mt-4 border-t border-border pt-4">
      <BackupList onRestore={handleRestoreClick} />
    </div>
  {:else}
    <GoogleConnectButton class="mt-4 w-full sm:w-auto" />
  {/if}
</section>

{#if toRestore}
  <RestoreConfirmModal
    bind:open={restoreOpen}
    backupId={toRestore.id}
    backupLabel={toRestore.label}
    onConfirm={handleRestored}
  />
{/if}
