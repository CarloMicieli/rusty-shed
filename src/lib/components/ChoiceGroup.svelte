<script lang="ts" generics="T extends string">
  /** A labelled set of cards to pick one value from, backed by native radio buttons. */
  import type { ClassValue } from 'svelte/elements';

  interface Props {
    label: string;
    /** Name of the radio group, unique in the page */
    name: string;
    /** Null while nothing is chosen */
    value: T | null;
    options: readonly { value: T; label: string; helper?: string }[];
    onSelect: (value: T) => void;
    disabled?: boolean;
    /** Classes of the grid holding the cards, such as its columns */
    class?: ClassValue;
  }

  const {
    label,
    name,
    value,
    options,
    onSelect,
    disabled = false,
    class: className
  }: Props = $props();
</script>

<fieldset {disabled}>
  <legend class="mb-2 text-sm font-medium">{label}</legend>
  <div class={['grid gap-2', className]}>
    {#each options as option (option.value)}
      <label
        class={[
          'flex min-h-11 cursor-pointer items-center gap-3 rounded-lg border px-3 py-2 transition-colors has-focus-visible:ring-2 has-focus-visible:ring-ring',
          option.value === value
            ? 'border-primary bg-primary/15'
            : 'border-border hover:border-primary/50'
        ]}
      >
        <input
          class="size-4 shrink-0 accent-primary outline-none"
          type="radio"
          {name}
          value={option.value}
          checked={option.value === value}
          onchange={() => onSelect(option.value)}
        />
        <span class="min-w-0">
          <span class="block text-sm font-medium">{option.label}</span>
          {#if option.helper}
            <span class="block text-xs text-muted-foreground">{option.helper}</span>
          {/if}
        </span>
      </label>
    {/each}
  </div>
</fieldset>
