<script lang="ts" module>
  export interface FilterChipOption {
    label: string;
    count?: number;
    selected: boolean;
    onSelect: () => void;
  }
</script>

<script lang="ts">
  interface Props {
    option: FilterChipOption;
    size?: 'sm' | 'md' | 'touch' | 'bar';
  }

  const { option, size = 'md' }: Props = $props();

  const sizes = {
    sm: 'px-2.5 py-0.5 text-xs',
    md: 'min-h-11 px-4 text-sm sm:min-h-9 sm:px-3.5',
    touch: 'min-h-11 px-4 text-sm',
    /** In a row above a list: for touch on phones, where the row scrolls */
    bar: 'min-h-11 shrink-0 px-4 text-sm whitespace-nowrap md:min-h-9 md:px-3.5'
  } as const;
</script>

<button
  type="button"
  aria-pressed={option.selected}
  class={[
    'cursor-pointer rounded-full border transition-colors',
    sizes[size],
    option.selected
      ? 'border-primary bg-primary/15 font-medium text-[color:var(--primary-text,var(--primary))]'
      : 'border-border text-muted-foreground hover:text-foreground'
  ]}
  onclick={option.onSelect}
>
  {option.label}
  {#if option.count !== undefined}
    <span class="ml-1 tabular-nums">{option.count}</span>
  {/if}
</button>
