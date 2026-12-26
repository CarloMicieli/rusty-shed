<script lang="ts">
  /** Backs up to Google Drive. Disabled when offline, not connected, or already at work. */
  import { Button } from '#lib/components/ui/button/index.ts';
  import CloudUpload from '@lucide/svelte/icons/cloud-upload';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { getCloudBackupController } from '../controllers/cloudBackup.svelte';
  import * as m from '#lib/paraglide/messages.js';

  interface Props {
    class?: string;
  }

  let { class: className }: Props = $props();

  const controller = getCloudBackupController();
</script>

<Button
  onclick={() => void controller.syncNow()}
  disabled={controller.isSyncing || !controller.isConnected || !controller.isOnline}
  class={className}
>
  {#if controller.isSyncing}
    <Loader2 class="animate-spin" aria-hidden="true" />
    {m.cloud_backup_syncing()}
  {:else}
    <CloudUpload aria-hidden="true" />
    {m.cloud_backup_sync_now()}
  {/if}
</Button>
