<script lang="ts">
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import Plus from '@lucide/svelte/icons/plus';
  import Bug from '@lucide/svelte/icons/bug';
  import Settings from '@lucide/svelte/icons/settings';
  import { page } from '$app/state';
  import { resolve } from '$app/paths';
  import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { getWishlistContext } from '#lib/features/wishlists/index.ts';
  import { MORE_MENU_GROUPS, PRIMARY_ITEMS, SECONDARY_ITEMS } from './navigation/config';
  import { isActive, isMoreButtonActive } from './navigation/utils';
  import type { NavigationItem } from './navigation/types';
  import AddMenu from './navigation/AddMenu.svelte';
  import MoreMenu from './navigation/MoreMenu.svelte';

  const wishlistService = getWishlistContext();
  const drawers = getGlobalDrawers();

  const defaultWishlist = $derived(wishlistService.defaultWishlist);
  const pathname = $derived(page.url.pathname as string);

  // Home and Collection sit left of the Add button, the rest to its right
  const leadingItems = PRIMARY_ITEMS.slice(0, 2);
  const trailingItems = PRIMARY_ITEMS.slice(2);

  // The sidebar footer holds Settings and Debug on desktop; on mobile this menu is the only way in
  const appItems = $derived<NavigationItem[]>([
    {
      id: 'settings',
      label: () => m.app_settings(),
      icon: Settings,
      href: '/settings',
      isPrimary: false,
      usePrefixMatch: true
    },
    ...(settingsState.settings.developerMode
      ? [
          {
            id: 'debug',
            label: () => m.app_debug(),
            icon: Bug,
            href: '/debug',
            isPrimary: false
          }
        ]
      : [])
  ]);

  let addMenuOpen = $state(false);
  let moreMenuOpen = $state(false);

  // While the menu is open it is what the user looks at, whatever the page behind it
  const moreActive = $derived(
    moreMenuOpen || isMoreButtonActive([...SECONDARY_ITEMS, ...appItems], pathname)
  );

  function closeMoreMenu() {
    moreMenuOpen = false;
  }

  function openAddMenu() {
    closeMoreMenu();
    addMenuOpen = true;
  }

  function addWishlistItem() {
    if (!wishlistService.wishlists.length) void wishlistService.fetchWishlists();
    drawers.addWishlistItem();
  }

  const slotClass =
    'relative flex h-full min-w-0 flex-1 flex-col items-center justify-center gap-1 text-xs font-medium transition-colors';

  function colorClass(active: boolean) {
    return active ? 'text-[color:var(--primary-text,var(--primary))]' : 'text-muted-foreground';
  }
</script>

<!-- eslint-disable svelte/no-navigation-without-resolve -->

{#snippet navLink(item: NavigationItem)}
  {const current = $derived(isActive(item, pathname))}
  {const active = $derived(current && !moreMenuOpen)}
  <a
    href={resolve(item.href as '/dashboard')}
    class={[slotClass, colorClass(active)]}
    onclick={closeMoreMenu}
    aria-current={current ? 'page' : undefined}
  >
    {#if active}
      {@render activeMark()}
    {/if}
    <item.icon size={22} />
    <span class="max-w-full truncate">{(item.shortLabel ?? item.label)()}</span>
    {#if item.id === 'wishlists' && defaultWishlist}
      <Badge variant="outline" class="absolute top-1 left-1/2 ml-2 bg-card px-1.5 text-xs">
        {defaultWishlist.openCount}
      </Badge>
    {/if}
  </a>
{/snippet}

{#snippet activeMark()}
  <span class="absolute top-0 left-1/2 h-0.5 w-8 -translate-x-1/2 rounded-b-full bg-primary"></span>
{/snippet}

<!-- Below the z-40 backdrops, so that drawers and dialogs cover the bar and keep their buttons reachable.
     Above the More menu, until its closing animation ends: the menu leaves the bar in sight. -->
<div
  id="bottom-navigation"
  class={[
    'fixed right-0 bottom-0 left-0 border-t border-border-subtle bg-card pb-[env(safe-area-inset-bottom)] lg:hidden',
    moreMenuOpen ? 'pointer-events-auto z-60' : 'z-30 transition-[z-index] delay-200 duration-0'
  ]}
>
  <nav aria-label={m.app_nav_main()} class="flex h-16 items-center">
    {#each leadingItems as item (item.id)}
      {@render navLink(item)}
    {/each}

    <button
      type="button"
      class={[slotClass, 'text-foreground']}
      aria-haspopup="dialog"
      aria-expanded={addMenuOpen}
      onclick={openAddMenu}
    >
      <span
        class="flex h-7 w-12 items-center justify-center rounded-full bg-primary text-foreground"
      >
        <Plus size={22} />
      </span>
      <span class="max-w-full truncate">{m.app_add()}</span>
    </button>

    {#each trailingItems as item (item.id)}
      {@render navLink(item)}
    {/each}

    <button
      type="button"
      class={[slotClass, colorClass(moreActive)]}
      aria-label={m.app_more_aria()}
      aria-haspopup="dialog"
      aria-expanded={moreMenuOpen}
      onclick={() => (moreMenuOpen = !moreMenuOpen)}
    >
      {#if moreActive}
        {@render activeMark()}
      {/if}
      <Ellipsis size={22} />
      <span class="max-w-full truncate">{m.app_more()}</span>
    </button>
  </nav>
</div>

<!-- Outside the bar: inside it they would be limited to its layer -->
<div class="lg:hidden">
  <AddMenu
    open={addMenuOpen}
    onClose={() => (addMenuOpen = false)}
    onAddPurchase={() => drawers.addPurchase()}
    onAddWishlistItem={addWishlistItem}
    onLogMaintenance={() => drawers.logMaintenance()}
  />

  <MoreMenu open={moreMenuOpen} onClose={closeMoreMenu} groups={MORE_MENU_GROUPS} {appItems} />
</div>
