<script lang="ts">
  import { cn } from '#lib/utils.js';
  import type { SymbolVehicle } from './find-symbol';
  import { rollingStockSymbol, SYMBOL_BOX } from './rolling-stock-symbol';

  interface Props {
    vehicle: SymbolVehicle;
    liveryId?: string | null;
    /** Only the outline, for a vehicle that the user has no model of */
    planned?: boolean;
    /** Without the space at both ends, to couple it to the next vehicle */
    cropped?: boolean;
    /** Facing right; the drawings face left */
    mirrored?: boolean;
    class?: string;
  }

  const {
    vehicle,
    liveryId = null,
    planned = false,
    cropped = false,
    mirrored = false,
    class: className
  }: Props = $props();

  const symbol = $derived(rollingStockSymbol(vehicle, liveryId));
  const width = $derived(cropped ? symbol.length : SYMBOL_BOX.width);
</script>

<svg
  viewBox="{(SYMBOL_BOX.width - width) / 2} 0 {width} {SYMBOL_BOX.height}"
  class={cn('shrink-0', planned && 'planned', mirrored && '-scale-x-100', className)}
  style={symbol.variables.join('; ') || undefined}
  data-symbol={symbol.name}
  aria-hidden="true"
>
  <!-- A file of the symbols folder, never something that a user wrote -->
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  {@html symbol.content}
</svg>

<style>
  /* An edge, as some vehicles are as dark or as light as the page */
  svg :global(.shell) {
    stroke: currentColor;
    stroke-opacity: 0.45;
    stroke-width: 0.6;
  }

  svg :global(.outline),
  .planned :global(.drawing) {
    display: none;
  }

  .planned :global(.outline) {
    display: inline;
    stroke: currentColor;
    stroke-width: 1.4;
  }
</style>
