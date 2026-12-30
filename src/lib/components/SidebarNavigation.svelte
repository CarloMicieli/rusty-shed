<script lang="ts">
  import Settings from '@lucide/svelte/icons/settings';
  import Bug from '@lucide/svelte/icons/bug';
  import ChevronsLeft from '@lucide/svelte/icons/chevrons-left';
  import ChevronsRight from '@lucide/svelte/icons/chevrons-right';
  import { page } from '$app/state';
  import { resolve } from '$app/paths';
  import * as m from '#lib/paraglide/messages.js';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { appState } from '#lib/state/app.svelte.ts';
  import { settingsState } from '#lib/state/settings.svelte.ts';
  import { getWishlistContext } from '#lib/features/wishlists/index.ts';
  import { NAVIGATION_GROUPS, SIDEBAR_MORE_ITEMS, SIDEBAR_SHORT_GROUPS } from './navigation/config';
  import { isActive, isMoreButtonActive } from './navigation/utils';
  import SidebarMoreMenu from './navigation/SidebarMoreMenu.svelte';
  import type { SidebarNavigationProps } from './navigation/types';
  import AppLogo from './AppLogo.svelte';

  let { collapsed = false, onToggle }: SidebarNavigationProps = $props();

  const wishlistService = getWishlistContext();

  const defaultWishlist = $derived(wishlistService.defaultWishlist);
  const pathname = $derived((page.url.pathname as string) || '');

  let content = $state<HTMLElement>();
  let availableHeight = $state(0);
  /** How high the whole list is, once it was on screen: with labels, or with the icons only */
  let fullHeight = $state.raw<{ expanded?: number; collapsed?: number }>({});

  const mode = $derived(collapsed ? 'collapsed' : 'expanded');
  const isShort = $derived((fullHeight[mode] ?? 0) > availableHeight);
  const groups = $derived(isShort ? SIDEBAR_SHORT_GROUPS : NAVIGATION_GROUPS);

  // Before the first paint, as the whole list has to be there to be measured. Its lines never wrap,
  // so the height stays the same while the sidebar changes its width.
  $effect(() => {
    // No height: the sidebar is hidden on small screens
    if (!content || availableHeight === 0 || fullHeight[mode] !== undefined) return;
    fullHeight = { ...fullHeight, [mode]: content.offsetHeight };
  });

  /** For windows too low even for the short list: brings the item of the open page into view */
  function reveal(link: HTMLElement) {
    // Collapsing moves the items, so it runs again then
    void collapsed;
    link.scrollIntoView({ block: 'nearest' });
  }

  function navLinkClass(active: boolean): string {
    return active
      ? 'bg-sidebar-primary/10 text-sidebar-primary'
      : 'text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground';
  }

  function itemClass(active: boolean): string {
    return `flex min-h-10 w-full scroll-my-4 items-center rounded-lg py-2 text-sm font-medium transition-colors ${
      collapsed ? 'justify-center px-2' : 'justify-start gap-3 px-4'
    } ${navLinkClass(active)}`;
  }
</script>

<!-- eslint-disable svelte/no-navigation-without-resolve -->

<nav
  aria-label={m.app_nav_main()}
  class="relative flex h-full w-full flex-col overflow-hidden bg-sidebar"
>
  <!-- Content -->
  <div class="relative z-10 flex h-full flex-col p-4">
    <!-- Logo -->
    <div class="mb-4 flex items-center {collapsed ? 'justify-center px-0' : 'gap-3 px-4'}">
      <AppLogo size={32} class="shrink-0 text-sidebar-primary" />
      {#if !collapsed}
        <h1
          class="text-xl font-bold tracking-tight text-sidebar-primary uppercase"
          style="filter: drop-shadow(0 1px 2px var(--sidebar-name-shadow));"
        >
          {m.app_name()}
        </h1>
      {/if}
    </div>

    <!-- Nav items -->
    <div class="min-h-0 flex-1 overflow-y-auto" bind:clientHeight={availableHeight}>
      <div bind:this={content} class="pb-4 {collapsed ? 'space-y-2' : 'space-y-3'}">
        {#each groups as group, index (group.id)}
          {#if collapsed}
            {#if index > 0}
              <div class="border-t border-sidebar-border"></div>
            {/if}
          {:else}
            <p
              id="nav-group-{group.id}"
              class="mb-1 truncate px-4 text-xs text-sidebar-muted-foreground"
            >
              {group.label()}
            </p>
          {/if}
          <ul
            class="space-y-0.5"
            aria-label={collapsed ? group.label() : undefined}
            aria-labelledby={collapsed ? undefined : `nav-group-${group.id}`}
          >
            {#each group.items as item (item.id)}
              <li class="relative overflow-hidden">
                {#if isActive(item, pathname)}
                  <div class="absolute inset-y-0 left-0 w-[2px] bg-sidebar-primary"></div>
                {/if}
                <a
                  href={resolve(item.href as '/dashboard')}
                  {@attach isActive(item, pathname) && reveal}
                  class={itemClass(isActive(item, pathname))}
                  aria-current={isActive(item, pathname) ? 'page' : undefined}
                  title={collapsed ? item.label() : undefined}
                >
                  <item.icon size={20} class="shrink-0" />
                  {#if !collapsed}
                    <span class="truncate tracking-wide">{item.label()}</span>
                    {#if item.id === 'wishlists' && defaultWishlist}
                      <Badge variant="outline" class="ml-auto">{defaultWishlist.openCount}</Badge>
                    {/if}
                  {/if}
                </a>
              </li>
            {/each}
          </ul>
        {/each}
        {#if isShort}
          <div class="relative overflow-hidden">
            {#if isMoreButtonActive(SIDEBAR_MORE_ITEMS, pathname)}
              <div class="absolute inset-y-0 left-0 w-[2px] bg-sidebar-primary"></div>
            {/if}
            <SidebarMoreMenu
              items={SIDEBAR_MORE_ITEMS}
              {pathname}
              {collapsed}
              linkClass={itemClass}
            />
          </div>
        {/if}
      </div>
    </div>

    <!-- Footer -->
    <div class="shrink-0 space-y-0.5 border-t border-sidebar-border pt-2">
      <!-- Toggle button -->
      <button
        onclick={onToggle}
        class="flex min-h-10 w-full items-center rounded-lg p-2 text-sidebar-muted-foreground transition-colors hover:bg-sidebar-accent hover:text-sidebar-foreground {collapsed
          ? 'justify-center'
          : 'justify-end px-4'}"
        aria-label={collapsed ? m.app_sidebar_expand() : m.app_sidebar_collapse()}
      >
        {#if collapsed}
          <ChevronsRight size={16} />
        {:else}
          <ChevronsLeft size={16} />
        {/if}
      </button>

      <!-- Settings link -->
      <div class="relative overflow-hidden">
        {#if pathname === '/settings'}
          <div class="absolute inset-y-0 left-0 w-[2px] bg-sidebar-primary"></div>
        {/if}
        <a
          href={resolve('settings')}
          class="flex min-h-10 w-full items-center rounded-lg py-2 text-sm font-medium transition-colors {collapsed
            ? 'justify-center px-2'
            : 'justify-start gap-3 px-4'} {navLinkClass(pathname === '/settings')}"
          aria-current={pathname === '/settings' ? 'page' : undefined}
          title={collapsed ? m.app_settings() : undefined}
        >
          <Settings size={20} class="shrink-0" />
          {#if !collapsed}
            <span class="tracking-wide">{m.app_settings()}</span>
          {/if}
        </a>
      </div>

      <!-- Debug link, for developers -->
      {#if settingsState.settings.developerMode}
        <div class="relative overflow-hidden">
          {#if pathname === '/debug'}
            <div class="absolute inset-y-0 left-0 w-[2px] bg-sidebar-primary"></div>
          {/if}
          <a
            href={resolve('debug')}
            class="flex min-h-10 w-full items-center rounded-lg py-2 text-sm font-medium transition-colors {collapsed
              ? 'justify-center px-2'
              : 'justify-start gap-3 px-4'} {navLinkClass(pathname === '/debug')}"
            aria-current={pathname === '/debug' ? 'page' : undefined}
            title={collapsed ? m.app_debug() : undefined}
          >
            <Bug size={20} class="shrink-0" />
            {#if !collapsed}
              <span class="tracking-wide">{m.app_debug()}</span>
            {/if}
          </a>
        </div>
      {/if}

      {#if !collapsed}
        <div
          class="px-4 py-2 text-center text-xs tracking-widest text-sidebar-muted-foreground uppercase"
        >
          {m.app_version_prefix()}
          {appState.version || '—'}
        </div>
      {/if}
    </div>
  </div>
</nav>
