<script lang="ts">
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { getCloudBackupController } from '../controllers/cloudBackup.svelte';
  import type { BackupListItem } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';

  /**
   * Props for BackupList component
   */
  interface Props {
    /** Callback fired when a restore action is requested */
    onRestore?: (backupId: string) => void;
  }

  let { onRestore }: Props = $props();

  const controller = getCloudBackupController();

  let backups = $derived(controller.backups);
  let isConnected = $derived(controller.isConnected);
  let isOnline = $derived(controller.isOnline);

  function handleRestore(backup: BackupListItem) {
    onRestore?.(backup.id);
  }

  function formatDate(isoString: string): string {
    try {
      const date = new Date(isoString);
      return new Intl.DateTimeFormat(regionalManager.locale, {
        year: 'numeric',
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit'
      }).format(date);
    } catch {
      return isoString;
    }
  }

  function formatRecordCount(value: number): string {
    const count = value.toLocaleString(regionalManager.locale);
    return value === 1
      ? m.cloud_backup_record_count_single({ count })
      : m.cloud_backup_record_count_multiple({ count });
  }
</script>

<section aria-labelledby="cloud-backups-title">
  <div class="flex items-baseline justify-between gap-4">
    <h3 id="cloud-backups-title" class="font-semibold">{m.cloud_backup_backups_title()}</h3>
    {#if backups.length > 0}
      <span class="text-sm text-muted-foreground tabular-nums">
        {backups.length === 1
          ? m.cloud_backup_backups_count_single({ count: backups.length })
          : m.cloud_backup_backups_count_multiple({ count: backups.length })}
      </span>
    {/if}
  </div>

  {#if !isConnected}
    <p class="mt-2 text-sm text-muted-foreground">{m.cloud_backup_backups_connect_prompt()}</p>
  {:else if !isOnline}
    <p class="mt-2 text-sm text-muted-foreground">{m.cloud_backup_backups_offline_prompt()}</p>
  {:else if backups.length === 0}
    <p class="mt-2 text-sm text-muted-foreground">{m.cloud_backup_backups_empty()}</p>
  {:else}
    <ul class="mt-2 divide-y divide-border">
      {#each backups as backup (backup.id)}
        <li class="flex items-center justify-between gap-4 py-3">
          <div class="min-w-0">
            <p class="flex flex-wrap items-center gap-2 text-sm font-medium">
              {formatDate(backup.createdAt)}
              {#if backup.isInitial}
                <Badge variant="secondary">{m.cloud_backup_initial_badge()}</Badge>
              {/if}
            </p>
            <p class="text-sm text-muted-foreground tabular-nums">
              {backup.sizeFormatted}
              {#if Number(backup.recordCount) > 0}
                · {formatRecordCount(Number(backup.recordCount))}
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
