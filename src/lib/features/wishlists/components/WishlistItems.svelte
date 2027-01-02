<script lang="ts">
  import type { WishlistItemView, WishlistPriority } from '#lib/bindings.ts';
  import { PRIORITY_LEVELS } from '../utils/priority';
  import WishlistItemCard from './WishlistItemCard.svelte';

  interface Props {
    items: WishlistItemView[];
    wishlistId: string;
    /** Gives each priority its own section; the ones without models are left out */
    byPriority?: boolean;
    onRemove?: (itemId: string) => void;
    onMove?: (itemId: string) => void;
    onPurchase?: (itemId: string) => void;
    onPriorityChange?: (itemId: string, priority: WishlistPriority) => void;
  }

  const { items, wishlistId, byPriority = false, ...handlers }: Props = $props();

  const sections = $derived(
    PRIORITY_LEVELS.map((level) => ({
      ...level,
      items: items.filter(({ priority }) => priority === level.priority)
    })).filter((section) => section.items.length > 0)
  );
</script>

{#snippet grid(list: WishlistItemView[])}
  <ul class="grid gap-3 sm:grid-cols-2 sm:gap-4 xl:grid-cols-3 2xl:grid-cols-4">
    {#each list as item (item.id)}
      <li><WishlistItemCard {item} {wishlistId} {...handlers} /></li>
    {/each}
  </ul>
{/snippet}

{#if byPriority}
  <div class="space-y-6">
    {#each sections as section (section.priority)}
      <section aria-labelledby="wishlist-priority-{section.priority}">
        <div class="mb-3 flex items-center gap-2">
          <span class={['size-2.5 rounded-full', section.color]} aria-hidden="true"></span>
          <h2
            id="wishlist-priority-{section.priority}"
            class="text-base font-semibold text-foreground"
          >
            {section.longLabel()}
          </h2>
          <span class="text-sm text-muted-foreground tabular-nums">{section.items.length}</span>
        </div>
        {@render grid(section.items)}
      </section>
    {/each}
  </div>
{:else}
  {@render grid(items)}
{/if}
