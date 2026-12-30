<script lang="ts">
  /** An action of a page header. In small windows it is in the PageBar, with its icon only. */
  import type { Component } from 'svelte';
  import { Button, type ButtonSize, type ButtonVariant } from '#lib/components/ui/button/index.ts';
  import { cn } from '#lib/utils.ts';

  interface Props {
    label: string;
    icon: Component<{ size?: number; class?: string; 'aria-hidden'?: 'true' }>;
    /** In place of the icon in small windows, where there is no label to explain it */
    compactIcon?: Props['icon'];
    variant?: ButtonVariant;
    size?: ButtonSize;
    disabled?: boolean;
    class?: string;
    onclick: () => void;
  }

  const {
    label,
    icon: Icon,
    compactIcon: CompactIcon,
    variant = 'rusty',
    size,
    disabled = false,
    class: className,
    onclick
  }: Props = $props();
</script>

<Button {variant} {size} {disabled} {onclick} class={cn('max-lg:size-11 max-lg:p-0!', className)}>
  <Icon size={18} class={CompactIcon && 'max-lg:hidden'} aria-hidden="true" />
  {#if CompactIcon}
    <CompactIcon size={18} class="lg:hidden" aria-hidden="true" />
  {/if}
  <span class="max-lg:sr-only">{label}</span>
</Button>
