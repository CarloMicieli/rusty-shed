<script lang="ts">
  import MoveRight from '@lucide/svelte/icons/move-right';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import type { WishlistItemView, WishlistPriority } from '#lib/bindings.ts';
  import ActionMenu, { type MenuAction } from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { PRIORITY_LEVELS, priorityChoice } from '../utils/priority';
  import { formatItemPrice, isOpenItem } from '../utils/wishlist-items';

  interface Props {
    item: WishlistItemView;
    wishlistId: string;
    viewMode?: 'grid' | 'table';
    onRemove?: (itemId: string) => void;
    onMove?: (itemId: string) => void;
    onPurchase?: (itemId: string) => void;
    onPriorityChange?: (itemId: string, priority: WishlistPriority) => void;
  }

  const {
    item,
    wishlistId,
    viewMode = 'grid',
    onRemove,
    onMove,
    onPurchase,
    onPriorityChange
  }: Props = $props();

  const model = $derived(item.railwayModel);

  const isOpen = $derived(isOpenItem(item));

  const price = $derived(formatItemPrice(item) ?? '—');

  const level = $derived(PRIORITY_LEVELS.find(({ priority }) => priority === item.priority));
  const priorityLabel = $derived(level?.label() ?? item.priority);

  const statusLabel = $derived.by(() => {
    switch (item.status) {
      case 'ON_ORDER':
        return m.wishlist_item_status_on_order();
      case 'PURCHASED':
        return m.wishlist_item_status_purchased();
      case 'IGNORED':
        return m.wishlist_item_status_ignored();
      default:
        return m.wishlist_item_status_wanted();
    }
  });

  const choice = $derived(
    isOpen && onPriorityChange
      ? priorityChoice(item.priority, (priority) => onPriorityChange(item.id, priority))
      : undefined
  );

  const actions = $derived.by(() => {
    const list: MenuAction[] = [];
    // A narrow table has no room for the button
    if (isOpen && onPurchase) {
      list.push({
        label: m.wishlist_item_card_purchase(),
        icon: ShoppingCart,
        onSelect: () => onPurchase(item.id)
      });
    }
    if (onMove) {
      list.push({
        label: m.wishlist_table_row_move_title(),
        icon: MoveRight,
        onSelect: () => onMove(item.id)
      });
    }
    if (onRemove) {
      list.push({
        label: m.wishlist_table_row_remove_title(),
        icon: Trash2,
        destructive: true,
        onSelect: () => onRemove(item.id)
      });
    }
    return list;
  });

  const cellClass = 'border-b border-border px-2 py-2 align-middle @2xl:px-3';

  function openItem() {
    void goto(resolve(`wishlists/${wishlistId}/items/${item.id}?view=${viewMode}`));
  }
</script>

{#snippet dot()}
  <span class={['size-2 shrink-0 rounded-full', level?.color]} aria-hidden="true"></span>
{/snippet}

<!-- The button in the row handles the keyboard; its click bubbles up to here -->
<tr class="cursor-pointer hover:bg-muted/50" onclick={openItem}>
  <th scope="row" class="{cellClass} text-left font-normal wrap-anywhere">
    <div class="flex items-center gap-3">
      <ModelThumbnail modelId={item.railwayModelId} class="hidden shrink-0 @md:flex" />
      <button type="button" class="min-w-0 flex-1 cursor-pointer rounded-sm text-left">
        <span class="line-clamp-2 font-medium text-foreground">
          {model.description || item.railwayModelId}
        </span>
        <span class="block text-xs text-muted-foreground">
          {model.manufacturer} • {model.productCode}
        </span>
        <!-- Stands in for the columns that a narrow table leaves out -->
        <span class="flex items-center gap-1.5 text-xs text-muted-foreground @2xl:hidden">
          {@render dot()}
          {item.status === 'WANTED' ? priorityLabel : `${priorityLabel} • ${statusLabel}`}
        </span>
      </button>
    </div>
  </th>
  <td class={[cellClass, 'hidden @2xl:table-cell', item.priority === 'HIGH' && 'font-semibold']}>
    <span class="flex items-center gap-1.5">
      {@render dot()}
      <span>{priorityLabel}</span>
    </span>
  </td>
  <td class="{cellClass} text-right tabular-nums @2xl:whitespace-nowrap">{price}</td>
  <td class="{cellClass} hidden whitespace-nowrap @2xl:table-cell">{statusLabel}</td>
  <td class={cellClass} onclick={(e) => e.stopPropagation()}>
    <div class="flex items-center justify-end gap-1">
      {#if isOpen && onPurchase}
        <Button
          variant="outline"
          size="sm"
          class="hidden @2xl:inline-flex"
          onclick={() => onPurchase(item.id)}
        >
          <ShoppingCart size={16} aria-hidden="true" />
          {m.wishlist_item_card_purchase()}
        </Button>
      {/if}
      {#if actions.length > 0 || choice}
        <ActionMenu label={m.wishlists_item_actions()} {actions} {choice} />
      {/if}
    </div>
  </td>
</tr>
