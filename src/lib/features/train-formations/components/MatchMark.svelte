<script lang="ts">
  import ArrowLeftRight from '@lucide/svelte/icons/arrow-left-right';
  import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
  import type { FormationElementView } from '#lib/bindings.ts';
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { matchDetails } from '../utils/vehicle-match';

  interface Props {
    /** The place, with the model it has */
    element: FormationElementView;
  }

  const { element }: Props = $props();

  const vehicle = $derived(element.assigned_vehicle);
  const isSubstitute = $derived(vehicle?.comparison.outcome === 'SUBSTITUTE');
  const Icon = $derived(isSubstitute ? ArrowLeftRight : CircleQuestionMark);
  const label = $derived(isSubstitute ? m.formations_substitute() : m.formations_not_certain());
  const details = $derived(vehicle ? matchDetails(element, vehicle) : []);
</script>

<!-- A model that is what the place asks for has no mark -->
{#if vehicle && vehicle.comparison.outcome !== 'MEETS'}
  <Tooltip.Root>
    <Tooltip.Trigger
      type="button"
      aria-label={[label, ...details].join('. ')}
      class="inline-flex min-h-11 items-center gap-1 rounded-sm px-1 text-xs font-medium text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring md:min-h-0"
    >
      <Icon size={14} aria-hidden="true" />
      {label}
    </Tooltip.Trigger>
    <Tooltip.Portal>
      <Tooltip.Content
        side="top"
        sideOffset={8}
        class="z-50 max-w-xs space-y-1 rounded-md border border-border bg-popover p-3 text-sm text-popover-foreground shadow-md"
      >
        {#each details as detail (detail)}
          <p>{detail}</p>
        {/each}
      </Tooltip.Content>
    </Tooltip.Portal>
  </Tooltip.Root>
{/if}
