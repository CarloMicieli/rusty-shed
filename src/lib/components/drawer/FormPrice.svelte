<script lang="ts">
  import CurrencyInput from '#lib/components/CurrencyInput.svelte';

  interface Props {
    label: string;
    value?: number | null;
    symbol: string;
    id?: string;
    placeholder?: string;
    disabled?: boolean;
    error?: string;
    /** Announces the error, for one that appears while the form is being filled in */
    isLive?: boolean;
    required?: boolean;
    inputClass?: string;
    onchange?: (value: number | null) => void;
  }

  let {
    label,
    value = $bindable<number | null>(null),
    error,
    isLive = false,
    required,
    ...rest
  }: Props = $props();
  const componentId = $props.id();
  const fieldId = $derived(rest.id ?? `drawer-price-${componentId}`);
  // The input has its own message for a text that can't be read
  const shownError = $derived(Number.isNaN(value) ? undefined : error);
</script>

<div class="space-y-1">
  <label for={fieldId} class="text-[10px] font-bold text-muted-foreground uppercase">
    {label}{required ? ' *' : ''}
  </label>
  <CurrencyInput
    bind:value
    {label}
    {...rest}
    id={fieldId}
    aria-invalid={shownError ? 'true' : undefined}
    aria-describedby={shownError ? `${fieldId}-error` : undefined}
  />
  {#if shownError}
    <p id={`${fieldId}-error`} class="text-xs text-destructive" role={isLive ? 'alert' : undefined}>
      {shownError}
    </p>
  {/if}
</div>
