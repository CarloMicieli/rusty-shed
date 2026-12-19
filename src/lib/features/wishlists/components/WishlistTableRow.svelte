<script lang="ts">
  import { onMount } from 'svelte';
  import MoveRight from '@lucide/svelte/icons/move-right';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { commands, type RailwayModelView, type WishlistItem } from '$lib/bindings';
  import ActionMenu, { type MenuAction } from '$lib/components/ActionMenu.svelte';
  import ModelThumbnail from '$lib/components/ModelThumbnail.svelte';
  import { Button } from '$lib/components/ui/button';
  import * as m from '$lib/paraglide/messages.js';
  import { getLocale } from '$lib/paraglide/runtime.js';
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import { isOpenItem } from '../utils/wishlist-items';

  interface Props {
    item: WishlistItem;
    wishlistId: string;
    viewMode?: 'grid' | 'table';
    onRemove?: (itemId: string) => void;
    onMove?: (itemId: string) => void;
    onPurchase?: (itemId: string) => void;
  }

  const { item, wishlistId, viewMode = 'grid', onRemove, onMove, onPurchase }: Props = $props();

  let model = $state.raw<RailwayModelView | null>(null);

  onMount(async () => {
    try {
      model = await commands.getRailwayModelById(item.railwayModelId, getLocale());
    } catch (e) {
      console.warn('Failed to load model details for wishlist table row', e);
    }
  });

  const isOpen = $derived(isOpenItem(item));

  const price = $derived(
    item.desiredPrice
      ? regionalManager.formatCurrencyWith(
          Number(item.desiredPrice.amount),
          item.desiredPrice.currency
        )
      : '—'
  );

  const priorityLabel = $derived.by(() => {
    if (item.priority === 'HIGH') return m.wishlist_priority_high();
    if (item.priority === 'LOW') return m.wishlist_priority_low();
    return m.wishlist_priority_normal();
  });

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

  const modelMetadata = $derived(
    [model?.manufacturer?.display, model?.productCode].filter(Boolean).join(' • ')
  );

  const actions = $derived.by(() => {
    const list: MenuAction[] = [];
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

  const cellClass = 'border-b border-border px-3 py-2 align-middle';

  function openItem() {
    void goto(resolve(`/wishlists/${wishlistId}/items/${item.id}?view=${viewMode}`));
  }
</script>

<!-- The button in the row handles the keyboard; its click bubbles up to here -->
<tr class="cursor-pointer hover:bg-muted/50" onclick={openItem}>
  <th scope="row" class="{cellClass} text-left font-normal">
    <div class="flex items-center gap-3">
      <ModelThumbnail modelId={item.railwayModelId} class="shrink-0" />
      <button type="button" class="min-w-0 flex-1 cursor-pointer rounded-sm text-left">
        <span class="line-clamp-2 font-medium text-foreground">
          {model?.description ?? item.railwayModelId}
        </span>
        <span class="block text-xs text-muted-foreground">{modelMetadata}</span>
      </button>
    </div>
  </th>
  <td class={[cellClass, item.priority === 'HIGH' && 'font-semibold']}>{priorityLabel}</td>
  <td class="{cellClass} text-right whitespace-nowrap tabular-nums">{price}</td>
  <td class="{cellClass} whitespace-nowrap">{statusLabel}</td>
  <td class={cellClass} onclick={(e) => e.stopPropagation()}>
    <div class="flex items-center justify-end gap-1">
      {#if isOpen && onPurchase}
        <Button variant="outline" size="sm" onclick={() => onPurchase(item.id)}>
          <ShoppingCart size={16} aria-hidden="true" />
          {m.wishlist_item_card_purchase()}
        </Button>
      {/if}
      {#if actions.length > 0}
        <ActionMenu label={m.wishlists_item_actions()} {actions} />
      {/if}
    </div>
  </td>
</tr>
