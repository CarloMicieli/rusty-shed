<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import type { FormationElementView } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import { loadLabel } from '../utils/wagon-loads';

  interface Props {
    /** The place, with what its wagon carries */
    element: Pick<FormationElementView, 'loads' | 'loads_too_long'>;
  }

  const { element }: Props = $props();

  const tooLong = $derived(element.loads_too_long);
</script>

{#if element.loads.length > 0}
  <ul aria-label={m.formations_loads()} class="text-foreground">
    {#each element.loads as load, index (index)}
      <li>{loadLabel(load)}</li>
    {/each}
  </ul>
  {#if tooLong}
    <p class="flex items-start gap-1 font-medium text-foreground">
      <TriangleAlert size={14} class="mt-1 shrink-0" aria-hidden="true" />
      {m.formations_loads_too_long({
        loads: regionalManager.formatNumber(tooLong.loads_mm ?? 0),
        wagon: regionalManager.formatNumber(tooLong.wagon_mm ?? 0)
      })}
    </p>
  {/if}
{/if}
