<script lang="ts">
  import type { FormationElementView } from '#lib/bindings.ts';
  import VehicleShape from './VehicleShape.svelte';

  interface Props {
    elements: FormationElementView[];
  }

  const { elements }: Props = $props();
</script>

<!-- Only a picture of the list below, so screen readers skip it -->
<div class="overflow-x-auto" aria-hidden="true">
  <div class="flex w-max min-w-full border-b-2 border-border px-1 pt-2">
    {#each elements as element (element.id)}
      <VehicleShape
        prototype={element.prototype}
        planned={!element.assigned_vehicle}
        class={[
          'w-18 sm:w-24',
          element.assigned_vehicle
            ? 'text-[color:var(--primary-text,var(--primary))]'
            : 'text-muted-foreground'
        ].join(' ')}
      />
    {/each}
  </div>
</div>
