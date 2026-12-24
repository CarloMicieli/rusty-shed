<script lang="ts">
  import CurrencyInput from '$lib/components/CurrencyInput.svelte';

  interface Props {
    label: string;
    value?: number | null;
    symbol: string;
    id?: string;
    placeholder?: string;
    disabled?: boolean;
    error?: string;
    required?: boolean;
    inputClass?: string;
    onchange?: (value: number | null) => void;
  }

  let { label, value = $bindable<number | null>(null), error, required, ...rest }: Props = $props();
  const componentId = $props.id();
  const fieldId = $derived(rest.id ?? `drawer-price-${componentId}`);
</script>

<div class="space-y-1">
  <label
    for={fieldId}
    class="text-[10px] font-bold tracking-[0.2em] text-muted-foreground uppercase"
    >{label}{required ? ' *' : ''}</label
  >
  <CurrencyInput bind:value {label} id={fieldId} {...rest} />
  <!-- The input has its own message for a text that can't be read -->
  {#if error && !Number.isNaN(value)}
    <p id={`${fieldId}-error`} class="text-xs text-destructive">{error}</p>
  {/if}
</div>
