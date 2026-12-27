<script lang="ts">
  /** Google Drive backup: the account, backing up now, and the backups to restore from. */
  import { onMount } from 'svelte';
  import CloudUpload from '@lucide/svelte/icons/cloud-upload';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import X from '@lucide/svelte/icons/x';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getToastMessage, type NormalizedError } from '#lib/shared/domain/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { toaster } from '#lib/toaster.ts';
  import { getCloudBackupContext } from '../CloudBackupState.svelte';
  import BackupList from './BackupList.svelte';
  import ConnectivityIndicator from './ConnectivityIndicator.svelte';
  import GoogleConnectButton from './GoogleConnectButton.svelte';

  const cloud = getCloudBackupContext();

  /** Why the last action failed */
  let failure = $state.raw<NormalizedError | null>(null);

  const lastBackup = $derived(
    cloud.lastBackupAt
      ? m.cloud_backup_last_sync({ timestamp: regionalManager.formatDateTime(cloud.lastBackupAt) })
      : m.cloud_backup_never_synced()
  );

  onMount(() => cloud.start());

  async function handleBackUp() {
    failure = null;
    const result = await cloud.backUp();
    if (result.ok) toaster.success({ title: m.cloud_backup_sync_success() });
    else failure = result.error;
  }

  function handleRestored() {
    toaster.success({
      title: m.cloud_backup_restore_success(),
      description: m.cloud_backup_restore_reload_notice()
    });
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

  {#if failure}
    <div
      class="mt-4 flex items-start gap-3 rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm"
      role="alert"
    >
      <p class="min-w-0 flex-1 break-words">{getToastMessage(failure)}</p>
      <button
        type="button"
        class="cursor-pointer rounded-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
        aria-label={m.common_dismiss()}
        onclick={() => (failure = null)}
      >
        <X size={18} aria-hidden="true" />
      </button>
    </div>
  {:else if cloud.error}
    <div
      class="mt-4 flex flex-wrap items-center justify-between gap-4 rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm"
      role="alert"
    >
      <p class="min-w-0 break-words">{getToastMessage(cloud.error)}</p>
      <Button variant="outline" size="sm" onclick={() => void cloud.loadAccount()}>
        {m.errors_retry_page()}
      </Button>
    </div>
  {/if}

  {#if cloud.isConnected}
    <div
      class="mt-4 flex flex-col gap-4 border-t border-border pt-4 md:flex-row md:items-center md:justify-between"
    >
      <div class="min-w-0">
        <p class="font-medium break-words">
          {m.cloud_backup_connected_as({ email: cloud.email ?? '' })}
        </p>
        <p class="text-sm text-muted-foreground">{lastBackup}</p>
      </div>
      <div class="flex gap-2">
        <GoogleConnectButton onFailure={(error) => (failure = error)} />
        <Button
          onclick={() => void handleBackUp()}
          disabled={cloud.isBackingUp || cloud.accountChange !== null || !cloud.isOnline}
          class="flex-1 md:flex-none"
        >
          {#if cloud.isBackingUp}
            <Loader2 class="animate-spin" aria-hidden="true" />
            {m.cloud_backup_syncing()}
          {:else}
            <CloudUpload aria-hidden="true" />
            {m.cloud_backup_sync_now()}
          {/if}
        </Button>
      </div>
    </div>

    <div class="mt-4 border-t border-border pt-4">
      <BackupList onRestored={handleRestored} />
    </div>
  {:else}
    <GoogleConnectButton class="mt-4 w-full sm:w-auto" onFailure={(error) => (failure = error)} />
  {/if}
</section>
