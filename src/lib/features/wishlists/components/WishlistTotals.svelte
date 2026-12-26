<script lang="ts">
  import type { WishlistItem } from '#lib/bindings.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import { sumTargetPrices } from '../utils/wishlist-items';

  interface Props {
    /** The models still to buy; bought and ignored ones don't belong in the total */
    items: WishlistItem[];
  }

  const { items }: Props = $props();

  const summary = $derived(sumTargetPrices(items));
  const total = $derived(
    summary.totals
      .map(({ amount, currency }) => regionalManager.formatCurrencyWith(amount, currency))
      .join(' + ')
  );
</script>

<p class="text-sm text-muted-foreground" aria-live="polite">
  {#if total}
    <span class="text-lg font-semibold text-foreground tabular-nums">{total}</span>
    {m.wishlists_to_spend()} ·
  {/if}
  {m.collection_result_count({ count: items.length })}
  {#if summary.unpricedCount > 0}
    · {m.wishlists_without_price({ count: summary.unpricedCount })}
  {/if}
</p>
