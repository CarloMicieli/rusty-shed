<script lang="ts">
  import LogoImage from '#lib/components/LogoImage.svelte';
  import { railwayCompanyLogos } from '#lib/state/railway-company-logos.svelte.ts';

  interface Props {
    companyId: string | null | undefined;
    /** The epoch of the model, which can have a logo of its own */
    epoch: string | null | undefined;
    /** The name of the company, only when it is not next to the logo */
    label?: string | null;
    /** Sets the height; the width follows the logo */
    class?: string;
  }

  const { companyId, epoch, label, class: className }: Props = $props();

  const logo = $derived(railwayCompanyLogos.find(companyId, epoch));
</script>

{#if logo}
  <LogoImage {logo} {label} class={className} data-testid="railway-company-logo" />
{/if}
