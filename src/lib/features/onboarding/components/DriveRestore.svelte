<script lang="ts">
  /** Connects a Google Drive account and restores one of its backups. */
  import { onMount } from 'svelte';
  import {
    BackupList,
    getCloudBackupContext,
    GoogleConnectButton
  } from '#lib/features/cloud-backup/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getToastMessage, type NormalizedError } from '#lib/shared/domain/index.ts';

  interface Props {
    onRestored: () => void;
  }

  const { onRestored }: Props = $props();

  const cloud = getCloudBackupContext();

  let failure = $state.raw<NormalizedError | null>(null);
  const error = $derived(failure ?? cloud.error);

  onMount(() => cloud.start());
</script>

<div class="space-y-4">
  {#if error}
    <p
      class="rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm break-words"
      role="alert"
    >
      {getToastMessage(error)}
    </p>
  {/if}

  {#if cloud.isConnected}
    <div class="flex flex-wrap items-center justify-between gap-2">
      <p class="min-w-0 text-sm font-medium break-words">
        {m.cloud_backup_connected_as({ email: cloud.email ?? '' })}
      </p>
      <GoogleConnectButton onFailure={(reason) => (failure = reason)} />
    </div>
    <div class="border-t border-border pt-4">
      <BackupList {onRestored} />
    </div>
  {:else}
    <p class="text-sm text-muted-foreground">{m.cloud_backup_backups_connect_prompt()}</p>
    <GoogleConnectButton class="w-full sm:w-auto" onFailure={(reason) => (failure = reason)} />
  {/if}
</div>
