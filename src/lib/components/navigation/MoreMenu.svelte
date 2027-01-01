<script lang="ts">
  import { page } from '$app/state';
  import { resolve } from '$app/paths';
  import BottomSheet from '#lib/components/BottomSheet.svelte';
  import * as m from '#lib/paraglide/messages.js';
  import type { MoreMenuProps, NavigationItem } from './types';
  import { isActive } from './utils';

  let { open = false, onClose, groups, appItems }: MoreMenuProps = $props();

  const pathname = $derived((page.url.pathname as string) || '');
</script>

{#snippet link(item: NavigationItem, layout: string)}
  <a
    href={resolve(item.href as '/dashboard')}
    onclick={onClose}
    class={[
      'flex items-center rounded-lg font-medium transition-colors',
      layout,
      isActive(item, pathname)
        ? 'bg-primary text-primary-foreground'
        : 'text-foreground hover:bg-muted'
    ]}
    aria-current={isActive(item, pathname) ? 'page' : undefined}
  >
    <item.icon size={24} class="shrink-0" />
    <span class="max-w-full wrap-break-word hyphens-auto">{item.label()}</span>
  </a>
{/snippet}

<BottomSheet
  bind:open={
    () => open,
    (next) => {
      if (!next) onClose();
    }
  }
  title={m.app_more()}
  clearOf="bottom-navigation"
  class="bottom-[calc(4rem+env(safe-area-inset-bottom))] max-h-[calc(90dvh-4rem-env(safe-area-inset-bottom))] lg:hidden"
>
  <div class="divide-y divide-border">
    {#each groups as group (group[0]?.id)}
      <ul class="grid grid-cols-3 gap-2 py-2 first:pt-0">
        {#each group as item (item.id)}
          <li>
            {@render link(
              item,
              'h-full min-h-18 flex-col justify-start gap-1.5 px-1 py-3 text-center text-xs'
            )}
          </li>
        {/each}
      </ul>
    {/each}
    <!-- Apart from the sections of the app -->
    <ul class="flex gap-2 pt-2">
      {#each appItems as item (item.id)}
        <li class="min-w-0 flex-1">
          {@render link(item, 'min-h-12 justify-center gap-2 px-2 text-sm')}
        </li>
      {/each}
    </ul>
  </div>
</BottomSheet>
