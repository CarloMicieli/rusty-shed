<script lang="ts">
  import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';
  import { cn } from '#lib/utils.js';

  interface Props {
    manufacturerId: string | null | undefined;
    /** Sets the height; the width follows the logo */
    class?: string;
  }

  const { manufacturerId, class: className }: Props = $props();

  const logo = $derived(manufacturerLogos.find(manufacturerId));
</script>

<!-- Decorative: the name of the manufacturer is always next to it -->
{#if logo}
  <!-- The logos are made for white paper, in every theme -->
  <span
    class={cn('inline-flex h-6 shrink-0 items-center rounded-sm bg-white p-1', className)}
    aria-hidden="true"
    data-testid="manufacturer-logo"
  >
    <svg viewBox="0 0 {logo.width} {logo.height}" class="h-full w-auto" focusable="false">
      <use href="#{logo.symbolId}" />
    </svg>
  </span>
{/if}
