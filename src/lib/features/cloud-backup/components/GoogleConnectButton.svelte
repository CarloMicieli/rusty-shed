<script lang="ts">
  /** Connects the Google Drive account, or disconnects the connected one. */
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import type { NormalizedError } from '#lib/shared/domain/index.ts';
  import { getCloudBackupContext } from '../CloudBackupState.svelte';

  interface Props {
    /** Called with the reason when it fails, and with null when a new attempt starts */
    onFailure: (error: NormalizedError | null) => void;
    class?: string;
  }

  let { onFailure, class: className }: Props = $props();

  const cloud = getCloudBackupContext();

  async function handleClick() {
    onFailure(null);
    const result = await (cloud.isConnected ? cloud.disconnect() : cloud.connect());
    if (!result.ok) onFailure(result.error);
  }
</script>

<Button
  variant={cloud.isConnected ? 'ghost' : 'default'}
  onclick={handleClick}
  disabled={cloud.accountChange !== null || cloud.isBackingUp}
  class={className}
>
  {#if cloud.accountChange}
    <Loader2 class="animate-spin" aria-hidden="true" />
  {/if}
  {#if cloud.accountChange === 'connecting'}
    {m.cloud_backup_connecting()}
  {:else if cloud.isConnected}
    {m.cloud_backup_disconnect()}
  {:else}
    {m.cloud_backup_connect_google()}
  {/if}
</Button>
