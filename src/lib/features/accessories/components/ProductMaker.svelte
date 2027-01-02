<script lang="ts">
  import ManufacturerLogo from '#lib/components/ManufacturerLogo.svelte';

  interface Props {
    manufacturerId: string;
    /** Shown for a manufacturer without a logo, and read out in place of the logo */
    manufacturerName: string;
    productCode: string;
  }

  const { manufacturerId, manufacturerName, productCode }: Props = $props();
</script>

<!-- Who makes a product, and its code there -->
<span class="flex min-w-0 items-center gap-1.5 text-muted-foreground">
  <ManufacturerLogo {manufacturerId} label={manufacturerName} class="h-5 max-w-24">
    <span class="truncate">{manufacturerName}</span>
  </ManufacturerLogo>
  <span class="max-w-1/2 shrink-0 truncate font-mono">{productCode}</span>
</span>
