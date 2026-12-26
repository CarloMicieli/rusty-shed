<script lang="ts">
  import { onMount } from 'svelte';
  import MoveRight from '@lucide/svelte/icons/move-right';
  import ShoppingCart from '@lucide/svelte/icons/shopping-cart';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { resolve } from '$app/paths';
  import { commands, type RailwayModelView, type WishlistItem } from '#lib/bindings.ts';
  import ActionMenu, { type MenuAction } from '#lib/components/ActionMenu.svelte';
  import ModelThumbnail from '#lib/components/ModelThumbnail.svelte';
  import { Badge } from '#lib/components/ui/badge/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import { formatItemPrice, isOpenItem } from '../utils/wishlist-items';

  interface Props {
    item: WishlistItem;
    wishlistId: string;
    onRemove?: (itemId: string) => void;
    onMove?: (itemId: string) => void;
    onPurchase?: (itemId: string) => void;
  }

  const { item, wishlistId, onRemove, onMove, onPurchase }: Props = $props();

  let model = $state.raw<RailwayModelView | null>(null);

  onMount(async () => {
    try {
      model = await commands.getRailwayModelById(item.railwayModelId, getLocale());
    } catch (e) {
      console.warn('Failed to load model details for wishlist item', e);
    }
  });

  const isOpen = $derived(isOpenItem(item));

  const price = $derived.by(() => {
    if (item.status !== 'PURCHASED') return formatItemPrice(item);
    if (!item.purchasedPrice) return null;
    const { amount, currency } = item.purchasedPrice;
    return m.wishlists_paid_price({
      price: regionalManager.formatCurrencyWith(Number(amount), currency)
    });
  });

  // "Wanted" is the normal case, so only the exceptions get a label
  const statusLabel = $derived.by(() => {
    switch (item.status) {
      case 'ON_ORDER':
        return m.wishlist_item_status_on_order();
      case 'PURCHASED':
        return m.wishlist_item_status_purchased();
      case 'IGNORED':
        return m.wishlist_item_status_ignored();
      default:
        return null;
    }
  });

  const actions = $derived.by(() => {
    const list: MenuAction[] = [];
    if (onMove) {
      list.push({
        label: m.wishlist_item_card_move(),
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
</script>

<!-- A row with a small photo on phones, a card with a large one from `sm` up -->
<article
  class="relative flex h-full gap-3 rounded-xl border border-border bg-card p-3 transition-colors hover:border-primary sm:flex-col"
>
  <ModelThumbnail
    modelId={item.railwayModelId}
    class="h-16 w-20 shrink-0 rounded-md sm:h-40 sm:w-full"
  />

  <div class="flex min-w-0 flex-1 flex-col gap-2">
    <div class="min-w-0">
      <p class="truncate text-xs text-muted-foreground">
        {#if model}
          {model.manufacturer?.display}
          <span class="font-mono">{model.productCode}</span>
        {:else}
          &nbsp;
        {/if}
      </p>
      <h3 class="text-sm leading-normal font-medium text-foreground">
        <!-- The link covers the whole card; the buttons sit above it -->
        <a
          href={resolve(`wishlists/${wishlistId}/items/${item.id}?view=grid`)}
          class="line-clamp-2 outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring"
        >
          {model?.description ?? item.railwayModelId}
        </a>
      </h3>
    </div>

    {#if (isOpen && item.priority === 'HIGH') || statusLabel}
      <div class="flex flex-wrap gap-1.5">
        {#if isOpen && item.priority === 'HIGH'}
          <Badge variant="default">{m.wishlist_item_card_high_priority()}</Badge>
        {/if}
        {#if statusLabel}
          <Badge variant="outline">{statusLabel}</Badge>
        {/if}
      </div>
    {/if}

    <div class="mt-auto flex items-center gap-1">
      <p
        class={[
          'min-w-0 flex-1 text-sm tabular-nums',
          price ? 'font-semibold text-foreground' : 'text-muted-foreground'
        ]}
      >
        {price ?? (isOpen ? m.wishlists_no_target_price() : '')}
      </p>
      {#if isOpen && onPurchase}
        <Button
          variant="outline"
          class="relative z-10 h-11 md:h-9"
          onclick={() => onPurchase(item.id)}
        >
          <ShoppingCart size={16} aria-hidden="true" />
          {m.wishlist_item_card_purchase()}
        </Button>
      {/if}
      {#if actions.length > 0}
        <ActionMenu label={m.wishlists_item_actions()} {actions} class="relative z-10" />
      {/if}
    </div>
  </div>
</article>
