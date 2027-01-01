<script lang="ts">
  /** Says why the catalogue can't be reached, and opens the settings of Android that fix it */
  import Settings from '@lucide/svelte/icons/settings';
  import WifiOff from '@lucide/svelte/icons/wifi-off';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { openNetworkAccessSettings } from '#lib/state/network.svelte.ts';
  import { toaster } from '#lib/toaster.ts';

  async function openSettings() {
    if (await openNetworkAccessSettings()) return;
    toaster.error(m.catalogue_lookup_network_settings_error());
  }
</script>

<div class="flex min-w-0 flex-1 basis-full flex-wrap items-center gap-3">
  <p class="flex min-w-0 flex-1 basis-60 items-start gap-2 text-xs text-muted-foreground">
    <WifiOff size={16} class="shrink-0" aria-hidden="true" />
    {m.catalogue_lookup_offline()}
  </p>
  <Button type="button" variant="outline" size="sm" onclick={() => void openSettings()}>
    <Settings size={16} />
    {m.catalogue_lookup_network_settings()}
  </Button>
</div>
