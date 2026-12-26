<script lang="ts" module>
  import type { Component } from 'svelte';

  export interface MenuAction {
    label: string;
    icon?: Component<{ size?: number | string; class?: string }>;
    destructive?: boolean;
    onSelect: () => void;
  }
</script>

<script lang="ts">
  import { DropdownMenu } from 'bits-ui';
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import { buttonVariants } from '#lib/components/ui/button/index.ts';
  import { cn } from '#lib/utils.js';

  interface Props {
    /** Accessible name of the button that opens the menu */
    label: string;
    actions: MenuAction[];
    class?: string;
  }

  const { label, actions, class: className }: Props = $props();
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger
    aria-label={label}
    title={label}
    class={cn(
      buttonVariants({ variant: 'ghost', size: 'icon' }),
      'size-11 shrink-0 md:size-9',
      className
    )}
  >
    <Ellipsis size={18} aria-hidden="true" />
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      align="end"
      sideOffset={4}
      class="z-50 min-w-48 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-md outline-hidden"
    >
      {#each actions as action (action.label)}
        {const Icon = $derived(action.icon)}
        <DropdownMenu.Item
          onSelect={action.onSelect}
          class={[
            'flex min-h-11 cursor-pointer items-center gap-3 rounded-sm px-3 text-sm outline-hidden data-highlighted:bg-accent data-highlighted:text-accent-foreground md:min-h-9',
            action.destructive && 'text-destructive data-highlighted:text-destructive'
          ]}
        >
          {#if Icon}<Icon size={16} />{/if}
          {action.label}
        </DropdownMenu.Item>
      {/each}
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>
