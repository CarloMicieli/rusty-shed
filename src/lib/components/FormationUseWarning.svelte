<script lang="ts">
  import { onMount } from 'svelte';
  import * as m from '#lib/paraglide/messages.js';
  import { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';

  interface Props {
    /** The owned vehicles that are about to leave the collection */
    vehicleIds: string[];
  }

  const { vehicleIds }: Props = $props();

  const usage = new FormationUsageState();
  const names = $derived([
    ...new Set(
      vehicleIds.flatMap((id) => usage.formationsOf(id)).map(({ formation_name }) => formation_name)
    )
  ]);
  const warning = $derived.by(() => {
    if (usage.error) return m.formations_usage_error();
    return names.length > 0 ? m.formations_leaving_warning({ names: names.join(', ') }) : null;
  });

  onMount(() => {
    if (vehicleIds.length > 0) void usage.load();
  });
</script>

<!-- Always there, so that a screen reader announces the text once it is known -->
<div role="status">
  {#if warning}
    <p class="text-sm font-medium text-foreground">{warning}</p>
  {/if}
</div>
