<script lang="ts">
  import type { PrototypeView } from '#lib/bindings.ts';
  import { cn } from '#lib/utils.js';
  import { vehicleKind } from '../utils/formation-vehicles';

  interface Props {
    prototype: PrototypeView;
    /** Drawn as an outline when the user has no model of it in the train */
    planned?: boolean;
    class?: string;
  }

  const { prototype, planned = false, class: className }: Props = $props();

  // Side views on a common rail; the windows are holes, so they show any background
  const SHAPES = {
    steam: 'M3 19V11H8V5H13V11H40V5H60V19ZM45 8V13H55V8Z',
    LOCOMOTIVE: 'M2 19V11L7 6H57L62 11V19ZM8 9V13H14V9ZM50 9V13H56V9ZM22 10V13H42V10Z',
    RAILCAR:
      'M2 19V13L8 5H56L62 13V19ZM9 8V13H15V8ZM19 8V13H25V8ZM29 8V13H35V8ZM39 8V13H45V8ZM49 8V13H55V8Z',
    PASSENGER_CAR:
      'M2 19V7Q2 5 4 5H60Q62 5 62 7V19ZM6 8V13H12V8ZM16 8V13H22V8ZM26 8V13H32V8ZM36 8V13H42V8ZM46 8V13H52V8Z',
    FREIGHT_CAR: 'M2 19V6H62V19ZM25 8V17H39V8Z'
  } as const;

  const kind = $derived(vehicleKind(prototype));
  const body = $derived(
    prototype.rollingStockType === 'STEAM_LOCOMOTIVE'
      ? SHAPES.steam
      : SHAPES[kind === 'ELECTRIC_MULTIPLE_UNIT' ? 'RAILCAR' : kind]
  );
  const hasPantograph = $derived(
    prototype.rollingStockType === 'ELECTRIC_LOCOMOTIVE' ||
      (kind === 'ELECTRIC_MULTIPLE_UNIT' && prototype.isMotorized)
  );
</script>

<svg viewBox="0 0 64 25" class={cn('w-14 shrink-0', className)} aria-hidden="true">
  <g fill={planned ? 'none' : 'currentColor'} stroke="currentColor" stroke-width={planned ? 1 : 0}>
    <path d={body} fill-rule="evenodd" />
    {#each [11, 19, 45, 53] as x (x)}
      <circle cx={x} cy="21.5" r="2.5" />
    {/each}
  </g>
  {#if hasPantograph}
    <path d="M30 6L36 3.5L30 1M26 1H34" fill="none" stroke="currentColor" />
  {/if}
</svg>
