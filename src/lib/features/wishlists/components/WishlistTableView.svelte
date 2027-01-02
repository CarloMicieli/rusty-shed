<script lang="ts">
  import type { WishlistItemView, WishlistPriority } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import WishlistTableRow from './WishlistTableRow.svelte';

  interface Props {
    items: WishlistItemView[];
    activeWishlistId: string | null;
    onRemove?: (itemId: string) => void;
    onMove?: (itemId: string) => void;
    onPurchase?: (itemId: string) => void;
    onPriorityChange?: (itemId: string, priority: WishlistPriority) => void;
  }

  const { items, activeWishlistId, ...handlers }: Props = $props();

  const headClass =
    'border-b border-border px-2 py-2 text-left text-xs font-medium text-muted-foreground @2xl:px-3';
</script>

{#if activeWishlistId && items.length === 0}
  <p class="py-8 text-center text-sm text-muted-foreground">{m.wishlists_items_empty()}</p>
{:else if items.length > 0}
  <!-- Columns follow the space the table gets, not the window, as the sidebar varies -->
  <div class="@container w-full">
    <table class="w-full border-separate border-spacing-0 text-sm">
      <thead>
        <tr>
          <th scope="col" class={headClass}>{m.wishlist_table_col_model()}</th>
          <th scope="col" class="{headClass} hidden @2xl:table-cell">
            {m.wishlist_table_col_priority()}
          </th>
          <th scope="col" class="{headClass} text-right">{m.wishlist_table_col_price_target()}</th>
          <th scope="col" class="{headClass} hidden @2xl:table-cell">
            {m.wishlist_table_col_status()}
          </th>
          <th scope="col" class="{headClass} text-right">{m.wishlist_table_col_actions()}</th>
        </tr>
      </thead>
      <tbody>
        {#each items as item (item.id)}
          <WishlistTableRow
            {item}
            wishlistId={activeWishlistId ?? ''}
            viewMode="table"
            {...handlers}
          />
        {/each}
      </tbody>
    </table>
  </div>
{/if}
