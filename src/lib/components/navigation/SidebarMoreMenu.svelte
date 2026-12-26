<!-- eslint-disable svelte/no-navigation-without-resolve -->
<script lang="ts">
  import { DropdownMenu } from 'bits-ui';
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import { resolve } from '$app/paths';
  import * as m from '#lib/paraglide/messages.js';
  import type { NavigationItem } from './types';
  import { isActive, isMoreButtonActive } from './utils';

  interface Props {
    items: NavigationItem[];
    pathname: string;
    collapsed: boolean;
    /** Classes of an item of the sidebar, by whether it is the open page */
    linkClass: (active: boolean) => string;
  }

  const { items, pathname, collapsed, linkClass }: Props = $props();

  const active = $derived(isMoreButtonActive(items, pathname));
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger
    class={linkClass(active)}
    aria-current={active ? 'true' : undefined}
    aria-label={collapsed ? m.app_more() : undefined}
    title={collapsed ? m.app_more() : undefined}
  >
    <Ellipsis size={20} class="shrink-0" aria-hidden="true" />
    {#if !collapsed}
      <span class="truncate tracking-wide">{m.app_more()}</span>
    {/if}
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      side="right"
      align="end"
      sideOffset={8}
      collisionPadding={8}
      class="z-50 min-w-48 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-md outline-hidden"
    >
      {#each items as item (item.id)}
        {const current = $derived(isActive(item, pathname))}
        <DropdownMenu.Item
          class={[
            'flex min-h-10 cursor-pointer items-center gap-3 rounded-sm px-3 text-sm outline-hidden data-highlighted:bg-accent data-highlighted:text-accent-foreground',
            current && 'font-semibold text-primary'
          ]}
        >
          {#snippet child({ props })}
            <a
              {...props}
              href={resolve(item.href as '/dashboard')}
              aria-current={current ? 'page' : undefined}
            >
              <item.icon size={20} class="shrink-0" />
              {item.label()}
            </a>
          {/snippet}
        </DropdownMenu.Item>
      {/each}
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>
