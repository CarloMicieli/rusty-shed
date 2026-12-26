<script lang="ts">
  /** Connects the Google Drive account, or disconnects the connected one. */
  import { Button } from '#lib/components/ui/button/index.ts';
  import { getCloudBackupController } from '../controllers/cloudBackup.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import Loader2 from '@lucide/svelte/icons/loader-2';

  interface Props {
    class?: string;
  }

  let { class: className }: Props = $props();

  const controller = getCloudBackupController();

  async function handleClick() {
    try {
      if (controller.isConnected) await controller.disconnectGoogle();
      else await controller.connectGoogle();
    } catch (err) {
      // The controller keeps the message, shown by the section
      console.error('Failed to change the Google account:', err);
    }
  }
</script>

<Button
  variant={controller.isConnected ? 'ghost' : 'default'}
  onclick={handleClick}
  disabled={controller.isLoading || controller.isSyncing}
  class={className}
>
  {#if controller.isLoading}
    <Loader2 class="animate-spin" aria-hidden="true" />
  {/if}
  {#if controller.isConnecting}
    {m.cloud_backup_connecting()}
  {:else if controller.isConnected}
    {m.cloud_backup_disconnect()}
  {:else}
    {m.cloud_backup_connect_google()}
  {/if}
</Button>
