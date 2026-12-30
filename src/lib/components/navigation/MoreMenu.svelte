<script lang="ts">
  import { page } from '$app/state';
  import { resolve } from '$app/paths';
  import BottomSheet from '#lib/components/BottomSheet.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { MoreMenuProps } from './types';
  import { isActive } from './utils';

  let { open = false, onClose, items }: MoreMenuProps = $props();

  const pathname = $derived((page.url.pathname as string) || '');
</script>

<BottomSheet
  bind:open={
    () => open,
    (next) => {
      if (!next) onClose();
    }
  }
  title={m.app_more()}
  class="lg:hidden"
>
  <ul class="space-y-1">
    {#each items as item (item.id)}
      <li>
        <a
          href={resolve(item.href as '/dashboard')}
          onclick={onClose}
          class={[
            'flex min-h-11 items-center gap-3 rounded-lg px-4 text-sm font-medium transition-colors',
            isActive(item, pathname)
              ? 'bg-primary text-primary-foreground'
              : 'text-foreground hover:bg-muted'
          ]}
          aria-current={isActive(item, pathname) ? 'page' : undefined}
        >
          <item.icon size={20} />
          <span>{item.label()}</span>
        </a>
      </li>
    {/each}
  </ul>
</BottomSheet>
