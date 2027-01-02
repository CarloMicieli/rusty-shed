<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import ActionMenu from '#lib/components/ActionMenu.svelte';
  import YearSelector from '#lib/components/YearSelector.svelte';
  import { regionalManager } from '#lib/state/regional.svelte.ts';
  import * as m from '#lib/paraglide/messages.js';
  import {
    formatPurchaseTotal,
    groupPurchases,
    purchaseYear,
    purchaseYears
  } from '../utils/purchases';
  import type { PurchaseRow } from '../utils/purchases';

  interface Props {
    purchases: PurchaseRow[];
    onEdit: (id: string) => void;
    onDelete: (id: string) => void;
  }

  const { purchases, onEdit, onDelete }: Props = $props();
  const headingId = $props.id();

  const years = $derived(purchaseYears(purchases));
  let chosenYear = $state<number | null>(null);
  /** The latest one until another is chosen, and when the chosen one has no purchases left */
  const year = $derived(
    [...years.recent, ...years.older].find((other) => other === chosenYear) ?? years.recent[0]
  );
  const shown = $derived(purchases.filter((purchase) => purchaseYear(purchase) === year));
  const groups = $derived(groupPurchases(shown));
</script>

<!-- What was bought in a year, with the lines of the same day and seller together -->
<section aria-labelledby={headingId}>
  <h2 id={headingId} class="mb-2 text-xl font-semibold">
    {m.track_inventory_detail_history_tab()}
  </h2>

  {#if purchases.length === 0}
    <p class="text-muted-foreground">{m.track_purchase_history_empty()}</p>
  {:else}
    <div class="mb-2 flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
      <YearSelector {years} selected={year} onSelect={(next) => (chosenYear = next)} />
      <p class="text-sm text-muted-foreground" aria-live="polite">
        {m.track_purchase_total_year({ year: String(year) })}:
        <span class="font-medium text-foreground tabular-nums">{formatPurchaseTotal(shown)}</span>
      </p>
    </div>
    <ul class="divide-y divide-border border-y border-border">
      {#each groups as group (group.key)}
        {const day = $derived(regionalManager.formatDate(group.date))}
        <li class="py-3">
          <div class="flex items-baseline justify-between gap-4">
            <h3 class="min-w-0 text-sm font-medium wrap-anywhere text-muted-foreground">
              <time datetime={group.date}>{day}</time>
              {#if group.sellerName}· {group.sellerName}{/if}
            </h3>
            <p class="text-right text-sm font-semibold text-foreground tabular-nums">
              {formatPurchaseTotal(group.purchases)}
            </p>
          </div>
          <ul>
            {#each group.purchases as purchase (purchase.id)}
              <li class="flex items-center gap-2 text-sm md:pl-4">
                <p class="min-w-0 flex-1 text-base wrap-anywhere text-foreground">
                  {purchase.quantity} × {purchase.title}
                </p>
                <div class="text-right whitespace-nowrap tabular-nums">
                  <p class="text-foreground">
                    {regionalManager.formatCurrencyWith(
                      purchase.price.amount,
                      purchase.price.currency
                    )}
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
                <ActionMenu
                  label={`${m.track_inventory_actions()}: ${purchase.title}, ${day}`}
                  actions={[
                    {
                      label: m.track_purchase_edit(),
                      icon: Pencil,
                      onSelect: () => onEdit(purchase.id)
                    },
                    {
                      label: m.track_purchase_delete(),
                      icon: Trash2,
                      destructive: true,
                      onSelect: () => onDelete(purchase.id)
                    }
                  ]}
                />
              </li>
            {/each}
          </ul>
        </li>
      {/each}
    </ul>
  {/if}
</section>
