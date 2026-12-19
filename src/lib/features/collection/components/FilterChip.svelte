<script lang="ts">
  import type { FilterOption } from '../utils/filter-groups';

  interface Props {
    option: FilterOption;
    size?: 'sm' | 'md' | 'touch';
  }

  const { option, size = 'md' }: Props = $props();

  const sizes = {
    sm: 'px-2.5 py-0.5 text-xs',
    md: 'min-h-9 px-3.5 text-sm',
    touch: 'min-h-11 px-4 text-sm'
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
