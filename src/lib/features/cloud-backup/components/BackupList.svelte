<script lang="ts">
  /** The backups of the connected account, each of which can replace the current data. */
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { Skeleton } from '#lib/components/ui/skeleton/index.ts';
  import type { BackupListItem } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getToastMessage } from '#lib/shared/domain/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { getCloudBackupContext } from '../CloudBackupState.svelte';
  import RestoreConfirmModal from './RestoreConfirmModal.svelte';

  interface Props {
    /** The app restarts by itself shortly after */
    onRestored: () => void;
  }

  let { onRestored }: Props = $props();

  const cloud = getCloudBackupContext();

  let restoreOpen = $state(false);
  let toRestore = $state.raw<BackupListItem | null>(null);

  function handleRestore(backup: BackupListItem) {
    toRestore = backup;
    restoreOpen = true;
  }

  function formatRecordCount(value: number): string {
    const count = regionalManager.formatNumber(value);
    return value === 1
      ? m.cloud_backup_record_count_single({ count })
      : m.cloud_backup_record_count_multiple({ count });
  }
</script>

<section aria-labelledby="cloud-backups-title">
  <div class="flex items-baseline justify-between gap-4">
    <h3 id="cloud-backups-title" class="font-semibold">{m.cloud_backup_backups_title()}</h3>
    {#if cloud.backups?.length}
      <span class="text-sm text-muted-foreground tabular-nums">
        {cloud.backups.length === 1
          ? m.cloud_backup_backups_count_single({ count: cloud.backups.length })
          : m.cloud_backup_backups_count_multiple({ count: cloud.backups.length })}
      </span>
    {/if}
  </div>

  {#if !cloud.isConnected}
    <p class="mt-2 text-sm text-muted-foreground">{m.cloud_backup_backups_connect_prompt()}</p>
  {:else if cloud.connectivity && !cloud.isOnline}
    <p class="mt-2 text-sm text-muted-foreground">{m.cloud_backup_backups_offline_prompt()}</p>
  {:else}
    {#if cloud.backupsError}
      <div class="mt-2 flex flex-wrap items-center justify-between gap-4 text-sm" role="alert">
        <p class="min-w-0 break-words">{getToastMessage(cloud.backupsError)}</p>
        <Button variant="outline" size="sm" onclick={() => void cloud.loadBackups()}>
          {m.errors_retry_page()}
        </Button>
      </div>
    {:else if !cloud.backups}
      <Skeleton class="mt-2 h-12 w-full" />
    {:else if cloud.backups.length === 0}
      <p class="mt-2 text-sm text-muted-foreground">{m.cloud_backup_backups_empty()}</p>
    {/if}
    <ul class="mt-2 divide-y divide-border">
      {#each cloud.backups ?? [] as backup (backup.id)}
        <li class="flex items-center justify-between gap-4 py-3">
          <div class="min-w-0">
            <p class="flex flex-wrap items-center gap-2 text-sm font-medium">
              {regionalManager.formatDateTime(backup.createdAt)}
              {#if backup.isInitial}
                <Badge variant="secondary">{m.cloud_backup_initial_badge()}</Badge>
              {/if}
            </p>
            <p class="text-sm text-muted-foreground tabular-nums">
              {backup.sizeFormatted}
              {#if backup.recordCount > 0}
                · {formatRecordCount(backup.recordCount)}
              {/if}
            </p>
          </div>
          <Button onclick={() => handleRestore(backup)} variant="outline" size="sm">
            {m.cloud_backup_restore()}
          </Button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

{#if toRestore}
  <RestoreConfirmModal
    bind:open={restoreOpen}
    backupId={toRestore.id}
    backupLabel={toRestore.label}
    {onRestored}
  />
{/if}
