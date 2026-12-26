<script lang="ts">
  import { page } from '$app/state';
  import { resolve } from '$app/paths';
  import { Sheet } from '#lib/components/ui/sheet/index.ts';
  import type { MoreMenuProps } from './types';
  import { isActive } from './utils';

  let { open = false, onClose, items }: MoreMenuProps = $props();

  const pathname = $derived((page.url.pathname as string) || '');

  function handleItemClick() {
    onClose();
  }

  function handleOpenChange(newOpen: boolean) {
    if (!newOpen) {
      onClose();
    }
  }
</script>

<Sheet
  {open}
  side="bottom"
  class="h-auto max-h-[85dvh] overflow-y-auto rounded-t-2xl pb-[env(safe-area-inset-bottom)] sm:h-auto"
  onOpenChange={handleOpenChange}
>
  <div class="flex flex-col space-y-2 px-4 py-4">
    <div class="space-y-2">
      {#each items as item (item.id)}
        <a
          href={resolve(item.href as '/dashboard')}
          onclick={() => handleItemClick()}
          class={[
            'flex items-center gap-3 rounded-lg px-4 py-3 text-sm font-medium transition-colors',
            isActive(item, pathname)
              ? 'bg-primary text-primary-foreground'
              : 'text-foreground hover:bg-muted'
          ]}
          aria-current={isActive(item, pathname) ? 'page' : undefined}
        >
          <item.icon size={20} />
          <span>{item.label()}</span>
        </a>
      {/each}
    </div>
  </div>
</Sheet>
