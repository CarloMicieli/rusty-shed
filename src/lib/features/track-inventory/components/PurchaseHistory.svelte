<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { TrackPurchaseView } from '$lib/bindings';
  import { Button } from '$lib/components';
  import { regionalManager } from '$lib/features/settings/RegionalManager.svelte';
  import * as m from '$lib/paraglide/messages.js';
  import { purchaseTotals, trackTitle } from '../utils/track-items';

  interface Props {
    purchases: TrackPurchaseView[];
    onEdit: (purchase: TrackPurchaseView) => void;
    onDelete: (purchase: TrackPurchaseView) => void;
  }

  const { purchases, onEdit, onDelete }: Props = $props();

  // ISO dates sort correctly as text
  const sorted = $derived(
    [...purchases].sort((a, b) => b.purchase_date.localeCompare(a.purchase_date))
  );
  const total = $derived(
    purchaseTotals(purchases)
      .map(({ amount, currency }) => regionalManager.formatCurrencyWith(amount, currency))
      .join(' + ')
  );
</script>

<section aria-labelledby="track-purchases">
  <div class="mb-2 flex flex-wrap items-baseline justify-between gap-x-4">
    <h2 id="track-purchases" class="text-xl font-semibold">
      {m.track_inventory_detail_history_tab()}
    </h2>
    {#if total}
      <p class="text-sm text-muted-foreground">
        {m.track_purchase_total()}: <span class="font-medium text-foreground">{total}</span>
      </p>
    {/if}
  </div>

  {#if sorted.length === 0}
    <p class="text-muted-foreground">{m.track_purchase_history_empty()}</p>
  {:else}
    <ul class="divide-y divide-border border-y border-border">
      {#each sorted as purchase (purchase.id)}
        {@const label = `${trackTitle(purchase.track_product)}, ${regionalManager.formatDate(purchase.purchase_date)}`}
        <li class="flex items-start gap-4 py-3 text-sm">
          <div class="min-w-0 flex-1">
            <p class="text-base font-medium wrap-anywhere text-foreground">
              {purchase.quantity} × {trackTitle(purchase.track_product)}
            </p>
            <p class="text-muted-foreground">
              <time datetime={purchase.purchase_date}>
                {regionalManager.formatDate(purchase.purchase_date)}
              </time>
              {#if purchase.seller_name}· {purchase.seller_name}{/if}
            </p>
          </div>
          <p class="font-medium whitespace-nowrap text-foreground tabular-nums">
            {regionalManager.formatCurrencyWith(purchase.price.amount, purchase.price.currency)}
          </p>
          <div class="flex shrink-0">
            <Button
              variant="ghost"
              class="size-11 p-0 md:size-9"
              aria-label={`${m.track_purchase_edit()}: ${label}`}
              title={m.track_purchase_edit()}
              onclick={() => onEdit(purchase)}
            >
              <Pencil size={16} aria-hidden="true" />
            </Button>
            <Button
              variant="ghost"
              class="size-11 p-0 text-destructive md:size-9"
              aria-label={`${m.track_purchase_delete()}: ${label}`}
              title={m.track_purchase_delete()}
              onclick={() => onDelete(purchase)}
            >
              <Trash2 size={16} aria-hidden="true" />
            </Button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>
