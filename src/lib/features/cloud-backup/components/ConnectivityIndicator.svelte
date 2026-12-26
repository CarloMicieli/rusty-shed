<script lang="ts">
  import Wifi from '@lucide/svelte/icons/wifi';
  import WifiOff from '@lucide/svelte/icons/wifi-off';
  import { connectivityStore } from '../stores/connectivity';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';

  interface Props {
    testId?: string;
  }

  let { testId }: Props = $props();

  let status = $derived($connectivityStore);
  const Icon = $derived(status?.isOnline === false ? WifiOff : Wifi);

  function formatCheckedAt(checkedAt: string): string {
    try {
      return new Intl.DateTimeFormat(regionalManager.locale, {
        hour: '2-digit',
        minute: '2-digit'
      }).format(new Date(checkedAt));
    } catch {
      return checkedAt;
    }
  }
</script>

<p
  class="flex flex-wrap items-center gap-x-2 text-sm text-muted-foreground"
  data-testid={testId}
  role="status"
>
  <Icon size={16} aria-hidden="true" class={status?.isOnline ? 'text-primary' : ''} />
  {#if status}
    <span class="font-medium text-foreground">
      {status.isOnline
        ? m.cloud_backup_connectivity_online()
        : m.cloud_backup_connectivity_offline()}
    </span>
    <span>
      {m.cloud_backup_connectivity_last_checked({ timestamp: formatCheckedAt(status.checkedAt) })}
    </span>
  {:else}
    <span>{m.cloud_backup_connectivity_checking()}</span>
  {/if}
</p>
