<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { Button } from '#lib/components/index.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { purchaseTotals } from '../utils/purchases';
  import type { PurchaseRow } from '../utils/purchases';

  interface Props {
    purchases: PurchaseRow[];
    onEdit: (id: string) => void;
    onDelete: (id: string) => void;
  }

  const { purchases, onEdit, onDelete }: Props = $props();
  const headingId = $props.id();

  // ISO dates sort correctly as text
  const sorted = $derived([...purchases].sort((a, b) => b.date.localeCompare(a.date)));
  const total = $derived(
    purchaseTotals(purchases)
      .map(({ amount, currency }) => regionalManager.formatCurrencyWith(amount, currency))
      .join(' + ')
  );
</script>

<section aria-labelledby={headingId}>
  <div class="mb-2 flex flex-wrap items-baseline justify-between gap-x-4">
    <h2 id={headingId} class="text-xl font-semibold">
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
        {const label = $derived(`${purchase.title}, ${regionalManager.formatDate(purchase.date)}`)}
        <li class="flex items-start gap-4 py-3 text-sm">
          <div class="min-w-0 flex-1">
            <p class="text-base font-medium wrap-anywhere text-foreground">
              {purchase.quantity} × {purchase.title}
            </p>
            <p class="text-muted-foreground">
              <time datetime={purchase.date}>
                {regionalManager.formatDate(purchase.date)}
              </time>
              {#if purchase.sellerName}· {purchase.sellerName}{/if}
            </p>
          </div>
          <div class="text-right whitespace-nowrap tabular-nums">
            <p class="font-medium text-foreground">
              {regionalManager.formatCurrencyWith(purchase.price.amount, purchase.price.currency)}
            </p>
            {#if purchase.unitPrice}
              <p class="text-muted-foreground">
                {m.purchase_unit_price({
                  price: regionalManager.formatCurrencyWith(
                    purchase.unitPrice.amount,
                    purchase.unitPrice.currency
                  )
                })}
              </p>
            {/if}
          </div>
          <div class="flex shrink-0">
            <Button
              variant="ghost"
              class="size-11 p-0 md:size-9"
              aria-label={`${m.track_purchase_edit()}: ${label}`}
              title={m.track_purchase_edit()}
              onclick={() => onEdit(purchase.id)}
            >
              <Pencil size={16} aria-hidden="true" />
            </Button>
            <Button
              variant="ghost"
              class="size-11 p-0 text-destructive md:size-9"
              aria-label={`${m.track_purchase_delete()}: ${label}`}
              title={m.track_purchase_delete()}
              onclick={() => onDelete(purchase.id)}
            >
              <Trash2 size={16} aria-hidden="true" />
            </Button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>
