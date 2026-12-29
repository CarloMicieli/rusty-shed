<script lang="ts">
  import type { Snippet } from 'svelte';
  import LogoImage from '#lib/components/LogoImage.svelte';
  import { railwayCompanyLogos } from '#lib/state/railway-company-logos.svelte.ts';

  interface Props {
    companyId: string | null | undefined;
    /** The epoch of the model, which can have a logo of its own */
    epoch: string | null | undefined;
    /** The name of the company, which the logo replaces */
    label: string | null | undefined;
    /** Sets the height; the width follows the logo */
    class?: string;
    /** Shown for a company without a logo, such as its name */
    children?: Snippet;
  }

  const { companyId, epoch, label, class: className, children }: Props = $props();

  const logo = $derived(railwayCompanyLogos.find(companyId, epoch));
</script>

{#if logo}
  <LogoImage {logo} {label} class={className} data-testid="railway-company-logo" />
{:else}
  {@render children?.()}
{/if}
