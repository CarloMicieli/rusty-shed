<script lang="ts">
  import LogoImage from '#lib/components/LogoImage.svelte';
  import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';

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
  <LogoImage {logo} class={className} data-testid="manufacturer-logo" />
{/if}
