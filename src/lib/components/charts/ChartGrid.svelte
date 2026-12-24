<script lang="ts">
  import type { ChartScale } from './chart-scale';

  interface Props {
    scale: ChartScale;
    /** Labels each line on its left, where the chart has to leave room. No labels without it. */
    formatLabel?: (value: number) => string;
  }

  const { scale, formatLabel }: Props = $props();
</script>

<!-- Fills the closest positioned parent. Put it before the bars, so they cover the lines. -->
<div class="pointer-events-none absolute inset-0" aria-hidden="true">
  {#each scale.ticks as tick (tick)}
    <div
      data-grid-line
      class={['absolute inset-x-0 border-t border-border', tick > 0 && 'opacity-50']}
      style:bottom="{(tick / scale.max) * 100}%"
    ></div>
    {#if formatLabel}
      <span
        class="absolute right-full mr-2 translate-y-1/2 text-xs whitespace-nowrap text-muted-foreground tabular-nums"
        style:bottom="{(tick / scale.max) * 100}%"
      >
        {formatLabel(tick)}
      </span>
    {/if}
  {/each}
</div>
