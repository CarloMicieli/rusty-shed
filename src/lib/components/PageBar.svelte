<script lang="ts">
  /**
   * The title and the actions of the open page, in the bar at the top of the small windows.
   * A page without a PageHeader has a heading of its own, so it only gets the name of its section.
   * The home page has the name of the app instead, as the bottom navigation already says Home.
   */
  import { page } from '$app/state';
  import * as m from '#lib/paraglide/messages.js';
  import { pageBar } from '#lib/state/page-bar.svelte.ts';
  import AppBrand from './AppBrand.svelte';
  import { NAVIGATION_ITEMS } from './navigation/config';
  import { isActive } from './navigation/utils';

  const pathname = $derived((page.url.pathname as string) || '');
  const section = $derived(NAVIGATION_ITEMS.find((item) => isActive(item, pathname)));
  const titleClass = 'min-w-0 flex-1 truncate text-2xl font-bold';
</script>

{#if !pageBar.isWide}
  {#if section?.id === 'home'}
    <AppBrand class="flex-1" />
  {:else if pageBar.content}
    <h1 class={titleClass}>{pageBar.content.title}</h1>
  {:else}
    <p class={[titleClass, 'font-bebas tracking-wide']}>{section?.label() ?? m.app_name()}</p>
  {/if}
  {#if pageBar.content?.actions}
    <div class="flex shrink-0 items-center gap-1">
      {@render pageBar.content.actions()}
    </div>
  {/if}
{/if}
