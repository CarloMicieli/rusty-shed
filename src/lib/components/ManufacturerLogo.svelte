<script lang="ts">
  import type { Snippet } from 'svelte';
  import LogoImage from '#lib/components/LogoImage.svelte';
  import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';

  interface Props {
    manufacturerId: string | null | undefined;
    /** The name of the manufacturer, which the logo replaces */
    label: string | null | undefined;
    /** Sets the height; the width follows the logo */
    class?: string;
    /** Shown for a manufacturer without a logo, such as its name */
    children?: Snippet;
  }

  const { manufacturerId, label, class: className, children }: Props = $props();

  const logo = $derived(manufacturerLogos.find(manufacturerId));
</script>

{#if logo}
  <LogoImage {logo} {label} class={className} data-testid="manufacturer-logo" />
{:else}
  {@render children?.()}
{/if}
