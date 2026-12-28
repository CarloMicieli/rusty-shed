<script lang="ts">
  import DrawerInput from './DrawerInput.svelte';

  interface Props {
    label: string;
    id?: string;
    type?: string;
    min?: string | number;
    max?: string | number;
    /** Decimals are refused in a number unless this is given, e.g. as `any`. */
    step?: string | number;
    maxLength?: number;
    placeholder?: string;
    value?: string | number | null;
    disabled?: boolean;
    error?: string;
    required?: boolean;
    class?: string;
    'aria-invalid'?: boolean | 'true' | 'false';
    'aria-describedby'?: string;
    oninput?: (e: Event & { currentTarget: HTMLInputElement }) => void;
  }

  let {
    label,
    id,
    value = $bindable<string | number | null>(''),
    error,
    required,
    class: className,
    ...rest
  }: Props = $props();
  const componentId = $props.id();
  const fieldId = $derived(id ?? `drawer-input-${componentId}`);
  const describedBy = $derived(error ? `${fieldId}-error` : rest['aria-describedby']);
</script>

<div class="space-y-1">
  <label for={fieldId} class="text-[10px] font-bold text-muted-foreground uppercase">
    {label}{required ? ' *' : ''}
  </label>
  <DrawerInput
    bind:value
    id={fieldId}
    class={className}
    aria-invalid={error ? 'true' : rest['aria-invalid']}
    aria-describedby={describedBy}
    {...rest}
  />
  {#if error}
    <p id={`${fieldId}-error`} class="text-xs text-destructive">{error}</p>
  {/if}
</div>
