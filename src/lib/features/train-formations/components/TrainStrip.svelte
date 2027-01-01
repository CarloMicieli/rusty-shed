<script lang="ts">
  import type { FormationElementView } from '#lib/bindings.ts';
  import RollingStockSymbol from '#lib/components/rolling-stock-symbol/RollingStockSymbol.svelte';
  import { elementLivery } from '../utils/formation-vehicles';

  interface Props {
    elements: FormationElementView[];
  }

  const { elements }: Props = $props();
</script>

<!-- Only a picture of the list below, so screen readers skip it -->
<div class="overflow-x-auto" aria-hidden="true">
  <div class="flex w-max min-w-full border-b-2 border-border px-1 pt-2">
    {#each elements as element, index (element.id)}
      <!-- A driving trailer in the last place has its cab at the end of the train -->
      <RollingStockSymbol
        vehicle={element.prototype}
        liveryId={elementLivery(element)}
        planned={!element.assigned_vehicle}
        cropped
        mirrored={index > 0 &&
          index === elements.length - 1 &&
          element.prototype.rollingStockType === 'DRIVING_TRAILER'}
        class="h-9 w-auto text-muted-foreground sm:h-11"
      />
    {/each}
  </div>
</div>
