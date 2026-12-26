<script lang="ts">
  import Store from '@lucide/svelte/icons/store';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { SellerView, TrackedPriceView, WishlistItem } from '#lib/bindings.ts';
  import * as AlertDialog from '#lib/components/ui/alert-dialog/index.ts';
  import { Button } from '#lib/components/ui/button/index.ts';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { toaster } from '#lib/toaster.ts';
  import { getWishlistContext } from '../WishlistState.svelte';

  interface Props {
    item: WishlistItem;
    wishlistId: string;
    /** Where the names of the sellers come from */
    sellers: SellerView[];
    onRemoved?: () => void;
    /** Starts recording a price; the button is left out when missing */
    onTrackPrice?: () => void;
  }

  const { item, wishlistId, sellers, onRemoved, onTrackPrice }: Props = $props();
  const headingId = $props.id();
  const wishlistState = getWishlistContext();

  let removing = $state.raw<TrackedPriceView | null>(null);

  function describe({ sellerId, price, observedOn }: TrackedPriceView) {
    return {
      price: regionalManager.formatCurrencyWith(price.amount, price.currency),
      seller: sellers.find((seller) => seller.id === sellerId)?.name ?? '',
      date: regionalManager.formatDate(observedOn)
    };
  }

  function summary(entry: TrackedPriceView): string {
    const { price, seller, date } = describe(entry);
    return [price, seller, date].filter(Boolean).join(' · ');
  }

  async function handleRemove() {
    const entry = removing;
    removing = null;
    if (!entry) return;
    const result = await wishlistState.removePrice({
      wishlistId,
      itemId: item.id,
      priceId: entry.id
    });
    if (!result.ok) {
      console.error('[Wishlist] Failed to delete the price:', result.error);
      toaster.error(m.wishlist_price_error_remove());
      return;
    }
    onRemoved?.();
  }
</script>

<section aria-labelledby={headingId} class="border-t border-border py-3">
  <h3 id={headingId} class="text-xs text-muted-foreground">{m.wishlist_price_section()}</h3>

  {#if item.trackedPrices.length === 0}
    <p class="py-1.5 text-sm text-muted-foreground italic">{m.wishlist_price_empty()}</p>
  {:else}
    <ul class="divide-y divide-border">
      {#each item.trackedPrices as entry (entry.id)}
        {const text = $derived(describe(entry))}
        <li class="flex items-center gap-2 py-1.5 text-sm">
          <div class="min-w-0 flex-1">
            <p class="font-semibold text-foreground tabular-nums">{text.price}</p>
            <p class="text-xs wrap-anywhere text-muted-foreground">
              {#if text.seller}{text.seller} ·{/if}
              <time datetime={entry.observedOn}>{text.date}</time>
            </p>
          </div>
          <Button
            variant="ghost"
            class="size-11 shrink-0 p-0 text-destructive md:size-9"
            aria-label={`${m.wishlist_price_remove()}: ${summary(entry)}`}
            title={m.wishlist_price_remove()}
            onclick={() => (removing = entry)}
          >
            <Trash2 size={16} aria-hidden="true" />
          </Button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if onTrackPrice}
    <Button variant="outline" class="mt-2 h-11 w-full md:h-9" onclick={onTrackPrice}>
      <Store size={16} aria-hidden="true" />
      {m.wishlist_price_track()}
    </Button>
  {/if}
</section>

{#if removing}
  <AlertDialog.Root open onOpenChange={(open) => !open && (removing = null)}>
    <AlertDialog.Content>
      <AlertDialog.Header>
        <AlertDialog.Title>{m.wishlist_price_remove_confirm_title()}</AlertDialog.Title>
        <AlertDialog.Description>{summary(removing)}</AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>{m.common_cancel()}</AlertDialog.Cancel>
        <AlertDialog.Action onclick={() => void handleRemove()}>
          {m.common_delete()}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    </AlertDialog.Content>
  </AlertDialog.Root>
{/if}
