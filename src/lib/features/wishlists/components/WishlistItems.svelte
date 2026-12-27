<script lang="ts">
  import type { WishlistItemView } from '#lib/bindings.ts';
  import WishlistItemCard from './WishlistItemCard.svelte';

  interface Props {
    items: WishlistItemView[];
    wishlistId: string;
    onRemove?: (itemId: string) => void;
    onMove?: (itemId: string) => void;
    onPurchase?: (itemId: string) => void;
  }

  const { items, wishlistId, ...handlers }: Props = $props();
</script>

<ul class="grid gap-3 sm:grid-cols-2 sm:gap-4 xl:grid-cols-3 2xl:grid-cols-4">
  {#each items as item (item.id)}
    <li><WishlistItemCard {item} {wishlistId} {...handlers} /></li>
  {/each}
</ul>
